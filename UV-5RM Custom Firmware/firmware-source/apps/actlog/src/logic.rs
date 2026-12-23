//! ACTIVITY LOG: listens to the home screen's frequency and writes down each time it was
//! busy: how long ago, for how long, and how strong. MENU shows it as a graph, one column a
//! minute. It logs while it's open. Receive only.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const TALL: bool = H > W;
const SAMPLE: u32 = 500; // 50 ms
/// A gap shorter than this is still the same transmission.
const HANG: u32 = 10_000;
/// Anything shorter is a noise burst.
const SHORTEST: u32 = 2_000;
const MINUTE: u32 = 600_000;
const KEEP: usize = 100;
const LIST_Y: i16 = BAR + 30;
const ROW_H: i16 = if TALL { 14 } else { 12 };
const ROWS: usize = ((H - LIST_Y - 14) / ROW_H) as usize;
const COLS: usize = (W - 12) as usize;
const GRAPH_H: i16 = if TALL { 80 } else { 54 };
const GRAPH_Y: i16 = LIST_Y + 6;

#[derive(Clone, Copy)]
struct Heard {
    /// Seconds after the app was opened.
    at: u32,
    /// In tenths of a second.
    long: u16,
    /// The strongest reading, as the radio gives it.
    peak: u16,
}

struct State {
    last: u32,
    /// Time since the app was opened, in 100 us steps and in seconds.
    part: u32,
    secs: u32,
    open: bool,
    /// The transmission being heard: when it began, how long, and how long it's been quiet.
    busy: bool,
    began: u32,
    long: u32,
    quiet: u32,
    peak: u16,
    log: [Heard; KEEP],
    count: usize,
    total: u32,
    /// Busy seconds in each minute, the newest at `col`.
    minutes: [u8; COLS],
    col: usize,
    minute_busy: u32,
    minute_part: u32,
    scroll: usize,
    graph: bool,
    full: bool,
    head: bool,
    list: bool,
}

const EMPTY: State = State {
    last: 0,
    part: 0,
    secs: 0,
    open: false,
    busy: false,
    began: 0,
    long: 0,
    quiet: 0,
    peak: 0,
    log: [Heard { at: 0, long: 0, peak: 0 }; KEEP],
    count: 0,
    total: 0,
    minutes: [0; COLS],
    col: 0,
    minute_busy: 0,
    minute_part: 0,
    scroll: 0,
    graph: false,
    full: false,
    head: false,
    list: false,
};

static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            // The loader clears this every time; the PC simulator reopens without it.
            #[cfg(not(target_os = "none"))]
            {
                *s = EMPTY;
            }
            s.full = true;
            s.last = (api.uptime_100us)();
            let hz = (api.get_master_freq)();
            (api.set_modulation)(u8::from((108_000_000..137_000_000).contains(&hz)));
            (api.set_bandwidth)((api.get_master_wide)());
            (api.set_subaudio_rx)(0);
            (api.set_sql_level)((api.settings_get)(0).clamp(1, 9) as u8);
            (api.set_rx_freq)(hz);
            (api.enter_rx)();
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind } => match (id, kind) {
            (KEY_MENU, SINGLE) => {
                s.graph = !s.graph;
                s.full = true;
            }
            (KEY_UP, PRESS | REPEAT) if s.scroll > 0 => {
                s.scroll -= 1;
                s.list = true;
            }
            (KEY_DOWN, PRESS | REPEAT) if s.scroll + ROWS < s.count.min(KEEP) => {
                s.scroll += 1;
                s.list = true;
            }
            _ => {}
        },
        // Its own clock, so a slow screen doesn't lose time.
        AppEvent::Tick { .. } => {
            let now = (api.uptime_100us)();
            let dt = now.wrapping_sub(s.last);
            if dt >= SAMPLE {
                s.last = now;
                sample(api, s, dt);
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn sample(api: &Api, s: &mut State, dt: u32) {
    s.part += dt;
    while s.part >= 10_000 {
        s.part -= 10_000;
        s.secs += 1;
        s.head = true;
        // The ages in the list change with the minutes, or the seconds of the first one.
        s.list |= s.secs % 60 == 0 || s.secs < 60;
    }
    let open = (api.squelch_open)();
    if open != s.open {
        s.open = open;
        s.head = true;
    }
    if open {
        if !s.busy {
            s.busy = true;
            s.began = s.secs;
            s.long = 0;
            s.peak = 0;
        } else {
            // A short gap counts as part of it.
            s.long += s.quiet;
        }
        s.quiet = 0;
        s.long += dt;
        s.peak = s.peak.max((api.read_rssi)());
    } else if s.busy {
        s.quiet += dt;
        if s.quiet >= HANG {
            s.busy = false;
            s.quiet = 0;
            if s.long >= SHORTEST {
                keep(s);
            }
        }
    }
    if open {
        s.minute_busy += dt;
        s.total += dt / 10;
    }
    s.minute_part += dt;
    s.minutes[s.col] = (s.minute_busy / 10_000).min(60) as u8;
    if s.minute_part >= MINUTE {
        s.minute_part -= MINUTE;
        s.minute_busy = 0;
        s.col = (s.col + 1) % COLS;
        s.minutes[s.col] = 0;
        s.list = true;
    }
}

fn keep(s: &mut State) {
    s.log[s.count % KEEP] = Heard { at: s.began, long: (s.long / 1000).min(u16::MAX as u32) as u16, peak: s.peak };
    s.count += 1;
    // The ring stays full once it is.
    if s.count >= 2 * KEEP {
        s.count -= KEEP;
    }
    // Someone reading further down keeps their place.
    if s.scroll > 0 {
        s.scroll = (s.scroll + 1).min(KEEP.min(s.count) - ROWS);
    }
    s.list = true;
    s.head = true;
}

/// A time in the two largest units that say enough.
fn span(api: &Api, secs: u32) -> Line {
    if secs < 60 {
        Line::new().n(api, secs).s(b"S")
    } else if secs < 3600 {
        Line::new().n(api, secs / 60).s(b"M")
    } else {
        Line::new().n(api, secs / 3600).s(b"H").n(api, secs / 60 % 60).s(b"M")
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, BAR, W as u16, (H - BAR) as u16, p.bg);
        bar(api, b"ACTIVITY LOG");
        let mut f = [0u8; 16];
        let n = ((api.fmt_freq)((api.get_master_freq)(), f.as_mut_ptr()) as usize).min(8);
        text(api, 6, BAR + 3, &f[..n], p.accent, p.bg, F6);
        let hint: &[u8] = if s.graph { b"MENU LIST" } else { b"MENU GRAPH" };
        text(api, 6, H - 11, hint, p.dim, p.bg, F6);
        s.head = true;
        s.list = true;
    }
    if core::mem::replace(&mut s.head, false) {
        (api.fill_rect)(W - 60, BAR + 3, 60, 10, p.bg);
        let (word, color): (&[u8], u16) = if s.open { (b"BUSY", p.ok) } else { (b"QUIET", p.dim) };
        text_right(api, W - 6, BAR + 3, word, color, p.bg, F6);
        (api.fill_rect)(0, BAR + 16, W as u16, 10, p.bg);
        let percent = if s.secs == 0 { 0 } else { (s.total / 10).min(s.secs * 1000) / 10 / s.secs };
        let calls = Line::new().n(api, s.count.min(KEEP) as u32).s(b" HEARD");
        text(api, 6, BAR + 16, calls.as_bytes(), p.text, p.bg, F6);
        let busy = Line::new().n(api, percent).s(b"% OF ").s(span(api, s.secs).as_bytes());
        text_right(api, W - 6, BAR + 16, busy.as_bytes(), p.text, p.bg, F6);
    }
    if !core::mem::replace(&mut s.list, false) {
        return;
    }
    (api.fill_rect)(0, LIST_Y, W as u16, (H - 14 - LIST_Y) as u16, p.bg);
    if s.graph {
        (api.fill_rect)(6, GRAPH_Y, COLS as u16, GRAPH_H as u16, p.card);
        for i in 0..COLS {
            // The newest minute is at the right.
            let busy = s.minutes[(s.col + 1 + i) % COLS] as i16;
            if busy > 0 {
                let h = (busy * GRAPH_H / 60).max(1);
                (api.fill_rect)(6 + i as i16, GRAPH_Y + GRAPH_H - h, 1, h as u16, p.accent);
            }
        }
        let y = GRAPH_Y + GRAPH_H + 3;
        let ago = Line::new().n(api, COLS as u32 / 60).s(b"H").n(api, COLS as u32 % 60).s(b"M AGO");
        text(api, 6, y, ago.as_bytes(), p.dim, p.bg, F5);
        text_right(api, W - 6, y, b"NOW", p.dim, p.bg, F5);
        return;
    }
    if s.count == 0 {
        text_center(api, W / 2, LIST_Y + 24, b"NOTHING YET", p.dim, p.bg, F6);
    }
    for i in 0..ROWS.min(s.count.min(KEEP) - s.scroll) {
        let h = s.log[(s.count - 1 - s.scroll - i) % KEEP];
        let y = LIST_Y + 2 + i as i16 * ROW_H;
        let ago = span(api, s.secs - h.at);
        text(api, 6, y, ago.as_bytes(), p.dim, p.bg, F6);
        let tenths = h.long as u32;
        let long = if tenths < 600 {
            Line::new().n(api, tenths / 10).s(b".").n(api, tenths % 10).s(b"S")
        } else {
            Line::new().n(api, tenths / 600).s(b"M").n(api, tenths / 10 % 60).s(b"S")
        };
        text_right(api, if TALL { 82 } else { 98 }, y, long.as_bytes(), p.text, p.bg, F6);
        // Half a dB a step from -160 dBm.
        let below = 160u32.saturating_sub(h.peak as u32 / 2);
        let strong = Line::new().s(b"-").n(api, below);
        text_right(api, W - 6, y, strong.as_bytes(), if below < 90 { p.ok } else { p.text }, p.bg, F6);
    }
}
