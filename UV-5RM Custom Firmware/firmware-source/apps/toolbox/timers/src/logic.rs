//! TIMERS: a stopwatch with laps, and a countdown that flashes the screen when it ends. It
//! can't beep, because the radio's tone function transmits. They run while this is open.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const TALL: bool = H > W;
const DIGIT_W: i16 = 22;
const DIGIT_H: i16 = 38;
const TIME_X: i16 = (W - 4 * (DIGIT_W + 3) - 8) / 2 - 2;
const TIME_Y: i16 = if TALL { 34 } else { 24 };
const INFO_Y: i16 = TIME_Y + DIGIT_H + 14;
const LAPS: usize = if TALL { 4 } else { 2 };
const FLASH: u32 = 3_000;
/// How long the screen flashes when the countdown starts over by itself.
const REPEAT_FLASH: u32 = 50_000;
const BLANK: u8 = 10;

struct State {
    countdown: bool,
    running: bool,
    /// Time already counted, in 100 us, and when the current run began.
    counted: u32,
    since: u32,
    laps: [u32; LAPS],
    lap_n: u32,
    lap_start: u32,
    /// The countdown's length as typed, MMSS.
    typed: [u8; 4],
    fresh: bool,
    again: bool,
    /// When the countdown ended, while the screen flashes.
    ended: Option<u32>,
    flash: bool,
    full: bool,
    info: bool,
    drawn: [u8; 5],
}

static mut STATE: State = State {
    countdown: false,
    running: false,
    counted: 0,
    since: 0,
    laps: [0; LAPS],
    lap_n: 0,
    lap_start: 0,
    typed: [1, 0, 0, 0],
    fresh: true,
    again: false,
    ended: None,
    flash: false,
    full: true,
    info: true,
    drawn: [BLANK; 5],
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    let now = (api.uptime_100us)();
    match ev {
        AppEvent::Enter => {
            s.full = true;
            (api.set_backlight_hold)(true);
        }
        AppEvent::Leave => (api.set_backlight_hold)(false),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => {
            (api.set_backlight_hold)(false);
            return to_menu(api, 0);
        }
        AppEvent::Key { id, kind: PRESS } => key(s, now, id),
        AppEvent::Tick { .. } => tick(s, now),
        AppEvent::Draw => draw(api, s, now),
        _ => {}
    }
    AppResult::Continue
}

impl State {
    fn elapsed(&self, now: u32) -> u32 {
        self.counted + if self.running { now.wrapping_sub(self.since) } else { 0 }
    }

    fn length(&self) -> u32 {
        let [a, b, c, d] = self.typed.map(u32::from);
        ((a * 10 + b) * 60 + c * 10 + d) * 10_000
    }

    fn reset(&mut self) {
        self.running = false;
        self.counted = 0;
        self.lap_n = 0;
        self.lap_start = 0;
        self.fresh = true;
        self.info = true;
    }
}

fn key(s: &mut State, now: u32, id: u8) {
    // Any key ends the flashing.
    if s.ended.take().is_some() {
        s.full = true;
        if !s.running {
            s.reset();
            return;
        }
    }
    match id {
        KEY_MENU => {
            if s.running {
                s.counted = s.elapsed(now);
            } else if s.countdown && s.length() == 0 {
                return;
            }
            s.running = !s.running;
            s.since = now;
            s.fresh = true;
        }
        KEY_STAR => {
            s.countdown = !s.countdown;
            s.reset();
            s.full = true;
        }
        KEY_POUND if s.countdown => s.again = !s.again,
        KEY_POUND if s.running => {
            let at = s.elapsed(now);
            s.laps[s.lap_n as usize % LAPS] = at - s.lap_start;
            s.lap_start = at;
            s.lap_n += 1;
        }
        0..=9 if s.countdown && !s.running => {
            if s.fresh {
                s.typed = [0; 4];
                s.fresh = false;
            }
            s.counted = 0;
            s.typed = [s.typed[1], s.typed[2], s.typed[3], id];
        }
        0 if !s.running => s.reset(),
        _ => return,
    }
    s.info = true;
}

fn tick(s: &mut State, now: u32) {
    if s.countdown && s.running && s.elapsed(now) >= s.length() {
        s.ended = Some(now);
        s.counted = 0;
        s.since = now;
        s.running = s.again;
        s.info = true;
    }
    if let Some(at) = s.ended {
        let passed = now.wrapping_sub(at);
        if s.running && passed > REPEAT_FLASH {
            s.ended = None;
            s.full = true;
        } else if s.flash != (passed / FLASH % 2 == 0) {
            s.flash = !s.flash;
            s.full = true;
        }
    }
}

/// Seven bars, as on a clock: top, upper left, upper right, middle, lower left, lower
/// right, bottom.
const BARS: [u8; 11] = [0x77, 0x24, 0x5D, 0x6D, 0x2E, 0x6B, 0x7B, 0x25, 0x7F, 0x6F, 0];

fn digit(api: &Api, x: i16, d: u8, on: u16, off: u16) {
    const T: i16 = 4;
    const HALF: i16 = (DIGIT_H - T) / 2;
    let bars = [
        (T, 0, DIGIT_W - 2 * T, T),
        (0, T, T, HALF - T),
        (DIGIT_W - T, T, T, HALF - T),
        (T, HALF, DIGIT_W - 2 * T, T),
        (0, HALF + T, T, HALF - T),
        (DIGIT_W - T, HALF + T, T, HALF - T),
        (T, 2 * HALF, DIGIT_W - 2 * T, T),
    ];
    for (i, (bx, by, w, h)) in bars.into_iter().enumerate() {
        let color = if BARS[d as usize] >> i & 1 != 0 { on } else { off };
        (api.fill_rect)(x + bx, TIME_Y + by, w as u16, h as u16, color);
    }
}

fn mmss(api: &Api, x: i16, y: i16, t: u32, fg: u16, bg: u16) {
    let s = t / 10_000;
    let d = |v: u32| b'0' + (v % 10) as u8;
    let out = [d(s / 600), d(s / 60), b':', d(s % 60 / 10), d(s), b'.', d(t / 1000)];
    text(api, x, y, &out, fg, bg, F6);
}

fn draw(api: &Api, s: &mut State, now: u32) {
    let p = pal();
    let lit = s.ended.is_some() && s.flash;
    let (fg, bg, off) = if lit { (p.bg, p.warn, p.warn) } else { (p.text, p.bg, p.card) };
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, BAR, W as u16, (H - BAR) as u16, bg);
        bar(api, if s.countdown { b"COUNTDOWN" } else { b"STOPWATCH" });
        s.drawn = [0xFF; 5];
        s.info = true;
        let colon = TIME_X + 2 * (DIGIT_W + 3) + 1;
        (api.fill_rect)(colon, TIME_Y + 10, 4, 4, fg);
        (api.fill_rect)(colon, TIME_Y + 24, 4, 4, fg);
    }
    let t = if s.ended.is_some() && !s.running {
        0
    } else if s.countdown {
        // Rounded up, so it shows 0:00 only when it's over.
        s.length().saturating_sub(s.elapsed(now)).div_ceil(10_000) * 10_000
    } else {
        s.elapsed(now)
    };
    let secs = t / 10_000;
    // Hours and minutes once the minutes run out of digits.
    let (left, right) = if secs < 6_000 { (secs / 60, secs % 60) } else { (secs / 3600 % 100, secs / 60 % 60) };
    let tenth = if s.countdown || secs >= 6_000 { BLANK } else { (t / 1000 % 10) as u8 };
    let digits = [(left / 10) as u8, (left % 10) as u8, (right / 10) as u8, (right % 10) as u8, tenth];
    for (i, &d) in digits.iter().enumerate() {
        if d == s.drawn[i] {
            continue;
        }
        if i < 4 {
            let x = TIME_X + i as i16 * (DIGIT_W + 3) + if i > 1 { 8 } else { 0 };
            digit(api, x, d, fg, off);
        } else {
            let shown = [if d == BLANK { b' ' } else { b'0' + d }];
            text(api, TIME_X + 4 * (DIGIT_W + 3) + 7, TIME_Y + DIGIT_H - 16, &shown, p.accent, bg, F9);
        }
    }
    s.drawn = digits;
    if !core::mem::replace(&mut s.info, false) {
        return;
    }
    (api.fill_rect)(0, INFO_Y, W as u16, (H - INFO_Y) as u16, bg);
    if s.ended.is_some() {
        text_center(api, W / 2, INFO_Y, b"TIME'S UP", fg, bg, F6);
        return;
    }
    let mut y = INFO_Y - 4;
    if s.countdown {
        text(api, 8, y, if s.again { b"REPEATS" } else { b"RUNS ONCE" }, p.accent, bg, F6);
    } else {
        for i in 0..(s.lap_n as usize).min(LAPS) {
            let n = s.lap_n as usize - 1 - i;
            let label = Line::new().s(b"LAP ").n(api, n as u32 + 1);
            text(api, 8, y, label.as_bytes(), p.dim, bg, F6);
            mmss(api, 62, y, s.laps[n % LAPS], p.text, bg);
            y += 12;
        }
    }
    let (first, second): (&[u8], &[u8]) = match (s.countdown, s.running) {
        (true, false) => (b"0-9 SET MENU START", b"* WATCH  # REPEAT"),
        (true, true) => (b"MENU PAUSE", b"* WATCH  # REPEAT"),
        (false, false) => (b"MENU START 0 CLEAR", b"* COUNTDOWN"),
        (false, true) => (b"MENU STOP  # LAP", b"* COUNTDOWN"),
    };
    text(api, 8, H - 24, first, p.dim, bg, F6);
    text(api, 8, H - 12, second, p.dim, bg, F6);
}
