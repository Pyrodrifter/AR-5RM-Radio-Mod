//! CPR PACE: the beat for chest compressions on an adult, for people who have learned CPR:
//! 100 to 120 a minute, 30 and then 2 breaths, and somebody else takes over every 2 minutes.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const BREATHS: u32 = 5 * 10_000;
/// How long the field lights up at every beat.
const LIT: u32 = 1_500;

struct State {
    run: bool,
    /// Beats a minute.
    rate: u32,
    /// Only pushing, without breaths.
    hands: bool,
    count: u32,
    /// Time since the last beat, or since the breaths began.
    t: u32,
    breathe: bool,
    all: u32,
    /// What's on the screen: lit, and the second.
    shown: (bool, u32),
    full: bool,
    dirty: bool,
}

const EMPTY: State = State {
    run: false, rate: 110, hands: false, count: 0, t: 0, breathe: false, all: 0, shown: (false, 0), full: true, dirty: true,
};
static mut STATE: State = EMPTY;

/// For the tests: the count, if it's time to breathe, and all the time.
#[allow(dead_code)]
pub fn now() -> (u32, bool, u32) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    (s.count, s.breathe, s.all)
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            *s = EMPTY;
            (api.set_backlight_hold)(true);
        }
        AppEvent::Leave => (api.set_backlight_hold)(false),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS } => {
            match id {
                5 => {
                    let (rate, hands) = (s.rate, s.hands);
                    *s = State { run: !s.run, rate, hands, ..EMPTY };
                    s.count = s.run as u32;
                }
                KEY_UP => s.rate = (s.rate + 5).min(120),
                KEY_DOWN => s.rate = (s.rate - 5).max(100),
                KEY_MENU => (s.hands, s.breathe, s.count, s.t) = (!s.hands, false, s.run as u32, 0),
                _ => return AppResult::Continue,
            }
            s.full = true;
        }
        AppEvent::Tick { dt_100us } if s.run => {
            s.all += dt_100us;
            s.t += dt_100us;
            let long = if s.breathe { BREATHS } else { 600_000 / s.rate };
            if s.t >= long {
                s.t -= long;
                s.dirty = true;
                if s.breathe {
                    (s.breathe, s.count) = (false, 1);
                } else if s.count == 30 && !s.hands {
                    s.breathe = true;
                } else {
                    s.count = s.count % 30 + 1;
                }
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let mid = W / 2;
    let full = core::mem::replace(&mut s.full, false);
    if full {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"CPR PACE", Line::new().n(api, s.rate).s(b"/MIN").as_bytes());
        text(api, 5, 117, if s.hands { b"MENU: 30 AND 2 BREATHS" } else { b"MENU: ONLY PUSHING" }, p.dim, p.bg, F6);
        if !s.run {
            for (i, (line, color)) in [(b"CALL FOR HELP FIRST" as &[u8], p.alert), (b"AND GET AN AED", p.alert), (b"", p.dim),
                (b"PUSH HARD, 2 INCHES DEEP", p.text), (b"IN THE MIDDLE OF THE CHEST", p.text), (b"", p.dim), (b"5 STARTS THE BEAT", p.ok),
                (b"FOR PEOPLE TRAINED IN CPR", p.dim)].into_iter().enumerate() {
                text_center(api, mid, 19 + i as i16 * 12, line, color, p.bg, F6);
            }
        }
    }
    if !s.run {
        return;
    }
    let lit = !s.breathe && s.t < LIT;
    let secs = s.all / 10_000;
    if full || core::mem::replace(&mut s.dirty, false) || lit != s.shown.0 {
        let color = if s.breathe { p.card } else if lit { p.accent } else { p.card_hi };
        let ink = if lit { p.bg } else { p.text };
        (api.fill_rect)(4, 18, 152, 62, color);
        if s.breathe {
            text_center(api, mid, 32, b"2 BREATHS", p.ok, color, F9);
            text_center(api, mid, 56, b"1 SECOND EACH", p.text, color, F6);
        } else {
            text_center(api, mid, 30, b"PUSH", ink, color, F9);
            text_center(api, mid, 52, Num::new(api, s.count).as_bytes(), ink, color, F9);
        }
    }
    if full || secs != s.shown.1 {
        (api.fill_rect)(0, 84, W as u16, 32, p.bg);
        let zero: &[u8] = if secs % 60 < 10 { b":0" } else { b":" };
        text(api, 5, 86, b"TIME", p.dim, p.bg, F6);
        text_right(api, 154, 86, Line::new().n(api, secs / 60).s(zero).n(api, secs % 60).as_bytes(), p.text, p.bg, F6);
        let left = 120 - secs % 120;
        if secs >= 120 && secs % 120 < 10 {
            text_center(api, mid, 100, b"CHANGE PLACES NOW", p.alert, p.bg, F6);
        } else {
            text(api, 5, 100, b"CHANGE PLACES IN", p.dim, p.bg, F6);
            text_right(api, 154, 100, Line::new().n(api, left).s(b" S").as_bytes(), if left <= 15 { p.warn } else { p.text }, p.bg, F6);
        }
    }
    s.shown = (lit, secs);
}
