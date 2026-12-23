//! SIGNAL SHAPE: measures 50 kHz to each side of the home screen's channel and tells how far
//! off its channel a transmitter is, and how wide. The width includes the receiver's own
//! filter. Silent, receive only.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const N: usize = 41;
const STEP: u32 = 2_500;
const SPAN: u32 = STEP * (N as u32 - 1) / 2;
const DWELL: u32 = 30;
/// 6 dB, in the half dB steps the radio reads in.
const DOWN: u16 = 12;
/// A signal has to be this much over the quietest point.
const CLEAR: u16 = 24;
const X: i16 = 18;
const BASE: i16 = 78;
const TALL: u16 = 44;

struct State {
    level: [u16; N],
    at: usize,
    passes: u32,
    hold: bool,
    full: bool,
    fresh: bool,
}

const EMPTY: State = State { level: [0; N], at: 0, passes: 0, hold: false, full: true, fresh: false };
static mut STATE: State = EMPTY;

/// How far the middle is from the channel, in Hz, and the width. `None` without a clear signal.
pub fn judge(level: &[u16; N]) -> Option<(i32, u32)> {
    let mut top = 0;
    let mut least = u16::MAX;
    for (i, &l) in level.iter().enumerate() {
        least = least.min(l);
        if l > level[top] {
            top = i;
        }
    }
    if level[top] < least + CLEAR {
        return None;
    }
    let over = |i: usize| level[i] + DOWN > level[top];
    let (mut a, mut b) = (top, top);
    while a > 0 && over(a - 1) {
        a -= 1;
    }
    while b < N - 1 && over(b + 1) {
        b += 1;
    }
    Some(((a + b) as i32 * (STEP / 2) as i32 - SPAN as i32, (b - a) as u32 * STEP + STEP))
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            *s = EMPTY;
            (api.set_modulation)(0);
            (api.set_bandwidth)(false);
            (api.set_subaudio_rx)(0);
            (api.set_rx_freq)((api.get_master_freq)());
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
        AppEvent::Key { id: KEY_MENU | 5, kind: SINGLE } => {
            s.hold = !s.hold;
            s.full = true;
        }
        AppEvent::Tick { .. } if !s.hold => measure(api, s),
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

fn measure(api: &Api, s: &mut State) {
    let low = (api.get_master_freq)() - SPAN;
    for _ in 0..5 {
        (api.retune_rx)(low + s.at as u32 * STEP, false);
        let from = (api.uptime_100us)();
        while (api.uptime_100us)().wrapping_sub(from) < DWELL {}
        let now = (api.read_rssi)();
        // Halfway from the last pass, so it's steady but follows.
        let was = s.level[s.at];
        // Rounded towards the new one, or it would stop just short of it.
        s.level[s.at] = if s.passes == 0 { now } else { (was + now + u16::from(now > was)) / 2 };
        s.at += 1;
        if s.at == N {
            s.at = 0;
            s.passes += 1;
            s.fresh = true;
            return;
        }
    }
}

/// Like "+2.5 KHZ".
fn khz(api: &Api, hz: i32) -> Line {
    let sign: &[u8] = if hz > 0 { b"+" } else if hz < 0 { b"-" } else { b"" };
    let tenths = (hz.unsigned_abs() + 50) / 100;
    Line::new().s(sign).n(api, tenths / 10).s(b".").n(api, tenths % 10).s(b" KHZ")
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        let mut f = [0u8; 16];
        let len = ((api.fmt_freq)((api.get_master_freq)(), f.as_mut_ptr()) as usize).min(8);
        title(api, b"SIG SHAPE", &f[..len]);
        for (x, label) in [(X + 1, b"-50" as &[u8]), (W / 2, b"0"), (X + 121, b"+50")] {
            text_center(api, x, BASE + 4, label, p.dim, p.bg, F5);
        }
        text(api, 8, H - 11, if s.hold { b"MENU GO ON" } else { b"MENU HOLD" }, p.dim, p.bg, F6);
        s.fresh = s.passes > 0;
    }
    if !core::mem::replace(&mut s.fresh, false) {
        return;
    }
    let least = s.level.iter().fold(u16::MAX, |a, &b| a.min(b));
    let most = s.level.iter().fold(0, |a, &b| a.max(b)).max(least + 40);
    let found = judge(&s.level);
    for (i, &l) in s.level.iter().enumerate() {
        let h = (l - least) * TALL / (most - least) + 1;
        let x = X + i as i16 * 3;
        // How far this one is from the middle of the signal.
        let far = (i as i32 * STEP as i32 - SPAN as i32) - found.map_or(0, |f| f.0);
        let inside = found.map_or(false, |f| far.unsigned_abs() * 2 < f.1);
        (api.fill_rect)(x, BASE - TALL as i16 - 1, 3, TALL + 1 - h, if i == N / 2 { p.line } else { p.bg });
        (api.fill_rect)(x, BASE - h as i16, 3, h, if inside { p.accent } else { p.card_hi });
    }
    (api.fill_rect)(8, 92, 150, 24, p.bg);
    if let Some((off, wide)) = found {
        let ok = off.unsigned_abs() <= STEP;
        text(api, 8, 92, if ok { b"ON CHANNEL" } else { b"OFF CHANNEL" }, if ok { p.ok } else { p.warn }, p.bg, F6);
        text_right(api, 152, 92, khz(api, off).as_bytes(), p.text, p.bg, F6);
        text(api, 8, 104, b"WIDTH", p.dim, p.bg, F6);
        text_right(api, 152, 104, khz(api, wide as i32).as_bytes().strip_prefix(b"+").unwrap_or(b""), p.text, p.bg, F6);
    } else {
        text(api, 8, 92, b"NO CLEAR SIGNAL", p.dim, p.bg, F6);
    }
}
