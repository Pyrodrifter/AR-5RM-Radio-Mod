//! KEY FOB: hold a car key or a gate remote next to the radio and press its button. The app
//! shows on which frequency it sends, and that its battery still works. It measures strength
//! only: it can't read, copy or send a code. Silent, receive only.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const N: usize = 6;
static BANDS: [(u32, &[u8]); N] =
    [(300_000, b"300"), (310_000, b"310"), (315_000, b"315"), (318_000, b"318"), (390_000, b"390"), (433_920, b"433.92")];
/// Remotes drift, so each band is measured here and this far to each side, in kHz.
const SIDE: u32 = 50;
const DWELL: u32 = 30;
/// 12 dB over what was there before.
const JUMP: u16 = 24;
/// The end of a press: half a second without it.
const GONE: u32 = 5_000;
const ROW_Y: i16 = 34;
const ROW_H: i16 = 13;

struct State {
    band: usize,
    /// Sixteen times what's usual on each band, or 0 before the first.
    usual: [u16; N],
    over: [u16; N],
    presses: [u32; N],
    /// The band being pressed, plus 1, and how long since it was last heard.
    on: usize,
    quiet: u32,
    /// The last one heard, plus 1.
    last: usize,
    rows: u8,
    full: bool,
    head: bool,
}

const EMPTY: State = State {
    band: 0, usual: [0; N], over: [0; N], presses: [0; N], on: 0, quiet: 0, last: 0, rows: 0, full: true, head: true,
};
static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            *s = EMPTY;
            (api.set_modulation)(0);
            (api.set_bandwidth)(true);
            (api.set_subaudio_rx)(0);
            (api.set_rx_freq)(BANDS[0].0 * 1000);
            (api.enter_rx)();
            quiet(api);
            (api.set_agc_fix)(0);
            (api.set_backlight_hold)(true);
        }
        AppEvent::Leave => {
            (api.set_agc_fix)(-1);
            quiet(api);
            (api.set_backlight_hold)(false);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: KEY_MENU, kind: SINGLE } => {
            (s.presses, s.last, s.full) = ([0; N], 0, true);
        }
        AppEvent::Tick { dt_100us } => measure(api, s, dt_100us),
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn quiet(api: &Api) {
    (api.set_holds_rx)(false);
    (api.set_af_out)(false);
    (api.set_speaker)(false);
}

fn measure(api: &Api, s: &mut State, dt: u32) {
    let b = s.band;
    let mut level = 0;
    for i in 0..3 {
        (api.retune_rx)((BANDS[b].0 - SIDE + i * SIDE) * 1000, true);
        // A remote switches on and off all the time, so this keeps the most of the wait.
        let from = (api.uptime_100us)();
        while (api.uptime_100us)().wrapping_sub(from) < DWELL {}
        for _ in 0..4 {
            level = level.max((api.read_rssi)());
        }
    }
    if s.usual[b] == 0 {
        s.usual[b] = level * 16;
    }
    let over = level.saturating_sub(s.usual[b] / 16);
    s.quiet += dt;
    if over >= JUMP {
        // Strong ones show up on the bands beside theirs too; the strongest one counts.
        if s.on == 0 {
            s.on = b + 1;
            s.presses[b] += 1;
        } else if s.on != b + 1 && over > s.over[s.on - 1] + 6 {
            s.presses[s.on - 1] = s.presses[s.on - 1].saturating_sub(1);
            s.presses[b] += 1;
            s.on = b + 1;
        }
        (s.last, s.quiet, s.head) = (s.on, 0, true);
    } else {
        s.usual[b] = s.usual[b] - s.usual[b] / 16 + level;
        if s.on != 0 && s.quiet >= GONE {
            (s.on, s.head) = (0, true);
        }
    }
    if over != s.over[b] {
        s.over[b] = over;
        s.rows |= 1 << b;
    }
    s.band = (b + 1) % N;
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"KEY FOB", b"MHZ");
        text(api, 8, H - 11, b"MENU START AGAIN", p.dim, p.bg, F6);
        (s.rows, s.head) = (u8::MAX, true);
    }
    if core::mem::replace(&mut s.head, false) {
        (api.fill_rect)(8, 18, 150, 12, p.bg);
        if s.last == 0 {
            text(api, 8, 19, b"PRESS IT NEXT TO ME", p.dim, p.bg, F6);
        } else {
            let line = Line::new().s(b"IT SENDS ON ").s(BANDS[s.last - 1].1);
            text(api, 8, 19, line.as_bytes(), if s.on != 0 { p.ok } else { p.text }, p.bg, F6);
        }
        s.rows |= if s.last == 0 { 0 } else { 1 << (s.last - 1) };
    }
    for i in 0..N {
        if s.rows & 1 << i == 0 {
            continue;
        }
        let y = ROW_Y + i as i16 * ROW_H;
        let mine = s.last == i + 1;
        text(api, 8, y, BANDS[i].1, if mine { p.text } else { p.dim }, p.bg, F6);
        // Up to 50 dB over the usual.
        let len = s.over[i].min(100) * 72 / 100;
        (api.fill_rect)(50, y + 2, len, 6, if s.over[i] >= JUMP { p.ok } else { p.accent });
        (api.fill_rect)(50 + len as i16, y + 2, 72 - len, 6, p.card_hi);
        if s.presses[i] > 0 {
            (api.fill_rect)(126, y, 32, 10, p.bg);
            text_right(api, 152, y, Line::new().n(api, s.presses[i].min(999)).s(b"X").as_bytes(), p.text, p.bg, F6);
        } else {
            (api.fill_rect)(126, y, 32, 10, p.bg);
        }
    }
    s.rows = 0;
}
