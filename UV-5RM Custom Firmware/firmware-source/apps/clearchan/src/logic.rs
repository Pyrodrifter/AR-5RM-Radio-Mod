//! CLEAR CHANNEL: listens to every family radio channel in turn and tells which one is used
//! the least, before you choose one for your group. Silent, receive only.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const MOST: usize = 22;
const DWELL: u32 = 30;
/// 8 dB over the quietest channel counts as in use.
const MARGIN: u16 = 16;
/// Passes before there's an answer.
const ENOUGH: u32 = 20;
static MURS: [u32; 5] = [151_820_000, 151_880_000, 151_940_000, 154_570_000, 154_600_000];
const BASE: i16 = 104;
const TALL: u32 = 34;

struct State {
    murs: bool,
    at: usize,
    now: [u16; MOST],
    /// Passes in which each channel was in use, and the sum of its levels.
    busy: [u32; MOST],
    sum: [u32; MOST],
    passes: u32,
    time: u32,
    shown: u32,
    full: bool,
    fresh: bool,
}

const EMPTY: State = State {
    murs: false, at: 0, now: [0; MOST], busy: [0; MOST], sum: [0; MOST], passes: 0, time: 0, shown: 0, full: true, fresh: false,
};
static mut STATE: State = EMPTY;

/// The channel's frequency; `i` counts from 0.
pub fn freq(murs: bool, i: usize) -> u32 {
    let n = i as u32;
    match i {
        _ if murs => MURS[i],
        0..=6 => 462_562_500 + n * 25_000,
        7..=13 => 467_562_500 + (n - 7) * 25_000,
        _ => 462_550_000 + (n - 14) * 25_000,
    }
}

fn count(s: &State) -> usize {
    if s.murs { MURS.len() } else { MOST }
}

/// The channel with the least use, and of those the one with the least noise.
fn best(s: &State) -> usize {
    let mut best = 0;
    for i in 1..count(s) {
        if (s.busy[i], s.sum[i]) < (s.busy[best], s.sum[best]) {
            best = i;
        }
    }
    best
}

/// For the tests: the best channel's number.
#[allow(dead_code)]
pub fn answer() -> usize {
    best(unsafe { &*core::ptr::addr_of!(STATE) }) + 1
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            *s = EMPTY;
            (api.set_modulation)(0);
            (api.set_bandwidth)(false);
            (api.set_subaudio_rx)(0);
            (api.set_rx_freq)(freq(false, 0));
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
        AppEvent::Key { id: id @ (KEY_MENU | 0), kind: SINGLE } => {
            *s = State { murs: s.murs != (id == KEY_MENU), ..EMPTY };
        }
        AppEvent::Tick { dt_100us } => {
            s.time += dt_100us;
            s.shown += dt_100us;
            measure(api, s);
        }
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
    for _ in 0..4 {
        (api.retune_rx)(freq(s.murs, s.at), false);
        let from = (api.uptime_100us)();
        while (api.uptime_100us)().wrapping_sub(from) < DWELL {}
        s.now[s.at] = (api.read_rssi)();
        s.at += 1;
        if s.at == count(s) {
            s.at = 0;
            let n = count(s);
            let least = s.now[..n].iter().fold(u16::MAX, |a, &b| a.min(b));
            for i in 0..n {
                s.busy[i] += u32::from(s.now[i] >= least + MARGIN);
                s.sum[i] += s.now[i] as u32;
            }
            s.passes += 1;
            if s.shown >= 5_000 || s.passes == ENOUGH {
                s.shown = 0;
                s.fresh = true;
            }
            return;
        }
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let n = count(s);
    let step = 144 / n as i16;
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"CLEAR CH", if s.murs { b"MURS" } else { b"FRS GMRS" });
        text(api, 8, 20, b"LISTENING", p.dim, p.bg, F9);
        text(api, 8, 40, b"TO EVERY CHANNEL", p.dim, p.bg, F6);
        text(api, 8, BASE + 3, b"1", p.dim, p.bg, F5);
        text_right(api, 8 + n as i16 * step, BASE + 3, Num::new(api, n as u32).as_bytes(), p.dim, p.bg, F5);
        text(api, 8, H - 11, if s.murs { b"MENU FAMILY  0 AGAIN" } else { b"MENU MURS    0 AGAIN" }, p.dim, p.bg, F6);
    }
    if !core::mem::replace(&mut s.fresh, false) {
        return;
    }
    let best = best(s);
    let ready = s.passes >= ENOUGH;
    if ready {
        (api.fill_rect)(8, 18, 150, 34, p.bg);
        text(api, 8, 20, b"BEST", p.dim, p.bg, F6);
        text(api, 40, 18, Line::new().s(b"CH ").n(api, best as u32 + 1).as_bytes(), p.ok, p.bg, F9);
        let mut f = [0u8; 16];
        let len = ((api.fmt_freq)(freq(s.murs, best), f.as_mut_ptr()) as usize).min(8);
        text_right(api, 152, 20, &f[..len], p.accent, p.bg, F6);
        let used = s.busy[best] * 100 / s.passes;
        let used = Line::new().s(b"USED ").n(api, used).s(b"%");
        text(api, 8, 40, used.as_bytes(), p.text, p.bg, F6);
        let time = Line::new().s(b"IN ").n(api, s.time / 10_000).s(b" SECONDS");
        text_right(api, 152, 40, time.as_bytes(), p.dim, p.bg, F6);
    }
    for i in 0..n {
        let h = (s.busy[i] * TALL / s.passes + 2) as u16;
        let color = if ready && i == best { p.ok } else if s.busy[i] * 10 > s.passes { p.warn } else { p.card_hi };
        let x = 8 + i as i16 * step;
        (api.fill_rect)(x, BASE - TALL as i16 - 2, step as u16 - 1, TALL as u16 + 2 - h, p.bg);
        (api.fill_rect)(x, BASE - h as i16, step as u16 - 1, h, color);
    }
}
