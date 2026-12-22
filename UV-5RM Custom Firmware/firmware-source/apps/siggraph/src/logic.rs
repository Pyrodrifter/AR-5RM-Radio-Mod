//! SIGNAL GRAPH: draws the strength of the frequency on the home screen over time, and
//! keeps two readings, A and B, to compare antennas or places. Receive only.
//!
//! The trace sweeps like a heart monitor instead of scrolling, so only a few columns
//! are redrawn at a time.

use app_theme::pal;
use bf5rh_abi::{Api, AppEvent, AppResult};

const SINGLE: u8 = 2;
const STAR: u8 = 10;
const MENU: u8 = 12;
const EXIT: u8 = 13;

const TALL: bool = cfg!(uv21r);
const W: i16 = if TALL { 128 } else { 160 };
const H: i16 = if TALL { 160 } else { 128 };
const GRAPH_X: i16 = 6;
const COLS: usize = (W - 12) as usize;
const GRAPH_Y: i16 = if TALL { 58 } else { 46 };
const GRAPH_H: i16 = if TALL { 56 } else { 48 };
const AB_Y: i16 = GRAPH_Y + GRAPH_H + 4;
const HINT_Y: i16 = if TALL { 134 } else { 114 };

/// How long the whole width lasts, and the time one column covers.
const SPANS: [(&[u8], u32); 3] =
    [(b"30S", 300_000 / COLS as u32), (b"3MIN", 1_800_000 / COLS as u32), (b"10MIN", 6_000_000 / COLS as u32)];

const SAMPLE: u32 = 500; // 50 ms
const NUMBERS: u32 = 3_000;
const RAW_MIN: u16 = 40; // -140 dBm
const RAW_SPAN: u16 = 100;
const RECENT: usize = 16;

struct State {
    span: usize,
    col: usize,
    since_sample: u32,
    since_col: u32,
    since_numbers: u32,
    col_sum: u32,
    col_n: u32,
    /// The last few numbers shown, whose average is what MENU saves.
    recent: [u16; RECENT],
    recent_n: usize,
    now: u16,
    peak: u16,
    sum: u32,
    n: u32,
    a: u16,
    b: u16,
    chrome: bool,
    numbers: bool,
    /// The height of the column to draw, or 0 for none.
    trace: Option<u16>,
    ab: bool,
}

static mut STATE: State = State {
    span: 0,
    col: 0,
    since_sample: 0,
    since_col: 0,
    since_numbers: 0,
    col_sum: 0,
    col_n: 0,
    recent: [0; RECENT],
    recent_n: 0,
    now: 0,
    peak: 0,
    sum: 0,
    n: 0,
    a: 0,
    b: 0,
    chrome: true,
    numbers: false,
    trace: None,
    ab: true,
};

pub fn entry(api: &Api, event: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match event {
        AppEvent::Enter => {
            s.a = 0;
            s.b = 0;
            s.span = 0;
            clear(s);
            let hz = (api.get_master_freq)();
            (api.set_monitor)(false);
            (api.set_modulation)(u8::from((108_000_000..=136_000_000).contains(&hz)));
            (api.set_bandwidth)((api.get_master_wide)());
            (api.set_subaudio_rx)(0);
            (api.set_sql_level)((api.settings_get)(0).clamp(1, 9) as u8);
            (api.set_rx_freq)(hz);
            (api.enter_rx)();
            (api.set_backlight_hold)(true);
        }
        AppEvent::Key { id, kind: SINGLE } => match id {
            EXIT => {
                (api.set_backlight_hold)(false);
                return AppResult::Exit;
            }
            STAR => {
                s.span = (s.span + 1) % SPANS.len();
                clear(s);
            }
            0 => {
                s.a = 0;
                s.b = 0;
                clear(s);
            }
            MENU if s.recent_n > 0 => save(s),
            _ => {}
        },
        AppEvent::Tick { dt_100us } => tick(api, s, dt_100us),
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn clear(s: &mut State) {
    s.col = 0;
    s.since_sample = 0;
    s.since_col = 0;
    s.since_numbers = 0;
    s.col_sum = 0;
    s.col_n = 0;
    s.recent_n = 0;
    s.peak = 0;
    s.sum = 0;
    s.n = 0;
    s.trace = None;
    s.chrome = true;
    s.ab = true;
}

/// The first press saves A, the next B, and one after that starts over with A.
fn save(s: &mut State) {
    let n = s.recent_n.min(RECENT);
    let mut sum = 0u32;
    for &v in &s.recent[..n] {
        sum += u32::from(v);
    }
    let value = (sum / n as u32).max(1) as u16;
    if s.a == 0 || s.b != 0 {
        s.a = value;
        s.b = 0;
    } else {
        s.b = value;
    }
    // The next reading starts fresh, so a change of antenna doesn't blur into it.
    s.recent_n = 0;
    s.ab = true;
}

fn tick(api: &Api, s: &mut State, dt: u32) {
    s.since_sample += dt;
    if s.since_sample < SAMPLE {
        return;
    }
    let passed = s.since_sample;
    s.since_sample = 0;
    let raw = (api.read_rssi)();
    s.now = raw;
    s.peak = s.peak.max(raw);
    s.sum += u32::from(raw);
    s.n += 1;
    // Ten hours of samples would overflow the sum; halving both keeps the average.
    if s.n >= 1 << 22 {
        s.sum /= 2;
        s.n /= 2;
    }
    s.recent[s.recent_n % RECENT] = raw;
    s.recent_n += 1;
    if s.recent_n >= 2 * RECENT {
        s.recent_n -= RECENT;
    }
    s.col_sum += u32::from(raw);
    s.col_n += 1;
    s.since_col += passed;
    if s.since_col >= SPANS[s.span].1 {
        // What is left over counts toward the next column, so the span stays true.
        s.since_col -= SPANS[s.span].1;
        s.trace = Some((s.col_sum / s.col_n) as u16);
        s.col_sum = 0;
        s.col_n = 0;
    }
    s.since_numbers += passed;
    if s.since_numbers >= NUMBERS {
        s.since_numbers = 0;
        s.numbers = true;
    }
}

fn text(api: &Api, x: i16, y: i16, value: &[u8], fg: u16, bg: u16) -> i16 {
    (api.draw_text)(x, y, value.as_ptr(), value.len() as u16, fg, bg, 1) as i16
}

/// Half a dB per step, from -160 dBm. `----` until there is a reading.
fn dbm(raw: u16) -> [u8; 4] {
    if raw == 0 {
        return *b"----";
    }
    let below = 160u16.saturating_sub(raw / 2);
    let mut out = [b'-', b'0' + (below / 100) as u8, b'0' + (below / 10 % 10) as u8, b'0' + (below % 10) as u8];
    if below < 100 {
        out[0] = b' ';
        out[1] = b'-';
    }
    out
}

fn height(raw: u16) -> i16 {
    ((raw.clamp(RAW_MIN, RAW_MIN + RAW_SPAN) - RAW_MIN) as i32 * (GRAPH_H - 1) as i32 / RAW_SPAN as i32) as i16
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if s.chrome {
        s.chrome = false;
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        app_theme::title(api, b"SIGNAL GRAPH", if TALL { b"" } else { SPANS[s.span].0 });
        let mut f = [0u8; 16];
        let len = (api.fmt_freq)((api.get_master_freq)(), f.as_mut_ptr()) as usize;
        text(api, 8, 17, &f[..len], p.text, p.bg);
        if TALL {
            text(api, 8, 29, b"NOW PEAK  AVG", p.dim, p.bg);
            text(api, 92, 17, SPANS[s.span].0, p.dim, p.bg);
            text(api, 8, HINT_Y, b"MENU SAVE A/B", p.dim, p.bg);
            text(api, 8, HINT_Y + 12, b"0 CLEAR  * TIME", p.dim, p.bg);
        } else {
            text(api, 8, 31, b"PEAK", p.dim, p.bg);
            text(api, 84, 31, b"AVG", p.dim, p.bg);
            text(api, 8, HINT_Y, b"MENU A/B 0 CLEAR * TIME", p.dim, p.bg);
        }
        (api.fill_rect)(GRAPH_X, GRAPH_Y, COLS as u16, GRAPH_H as u16, p.card);
        s.numbers = true;
    }
    if s.numbers {
        s.numbers = false;
        let avg = if s.n == 0 { 0 } else { (s.sum / s.n) as u16 };
        if TALL {
            text(api, 8, 41, &dbm(s.now), p.accent, p.bg);
            text(api, 38, 41, &dbm(s.peak), p.text, p.bg);
            text(api, 68, 41, &dbm(avg), p.text, p.bg);
            text(api, 98, 41, b"DBM", p.dim, p.bg);
        } else {
            let x = text(api, 84, 17, &dbm(s.now), p.accent, p.bg);
            text(api, x + 4, 17, b"DBM", p.dim, p.bg);
            text(api, 38, 31, &dbm(s.peak), p.text, p.bg);
            text(api, 108, 31, &dbm(avg), p.text, p.bg);
        }
    }
    if let Some(raw) = s.trace.take() {
        let x = GRAPH_X + s.col as i16;
        let h = height(raw).max(1);
        (api.fill_rect)(x, GRAPH_Y, 1, (GRAPH_H - h) as u16, p.card);
        (api.fill_rect)(x, GRAPH_Y + GRAPH_H - h, 1, h as u16, p.accent);
        // A gap ahead of the trace shows where it is.
        for gap in 1..4 {
            if s.col + gap < COLS {
                (api.fill_rect)(x + gap as i16, GRAPH_Y, 1, GRAPH_H as u16, p.card);
            }
        }
        s.col = (s.col + 1) % COLS;
    }
    if s.ab {
        s.ab = false;
        (api.fill_rect)(0, AB_Y, W as u16, 12, p.bg);
        let a = dbm(s.a);
        let b = dbm(s.b);
        text(api, 8, AB_Y, b"A", p.accent, p.bg);
        text(api, 17, AB_Y, &a, p.text, p.bg);
        text(api, if TALL { 45 } else { 52 }, AB_Y, b"B", p.accent, p.bg);
        text(api, if TALL { 54 } else { 61 }, AB_Y, &b, p.text, p.bg);
        if s.a != 0 && s.b != 0 {
            let better: &[u8] = if s.a == s.b { b"=" } else if s.a > s.b { b"A" } else { b"B" };
            let db = (s.a.abs_diff(s.b) + 1) / 2;
            let shown = [b'+', b'0' + (db / 10 % 10) as u8, b'0' + (db % 10) as u8];
            let x = text(api, if TALL { 86 } else { 98 }, AB_Y, better, p.ok, p.bg);
            let x = text(api, x + 2, AB_Y, &shown, p.ok, p.bg);
            if !TALL {
                text(api, x + 4, AB_Y, b"DB", p.dim, p.bg);
            }
        }
    }
}
