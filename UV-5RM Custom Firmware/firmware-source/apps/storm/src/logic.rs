//! STORM: how far away is the lightning? 5 when you see the flash and 5 when you hear the
//! thunder. Sound needs five seconds for a mile. Shelter if it's under 30 seconds, and stay
//! for 30 minutes after the last thunder, as the US weather service says.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/form.rs"]
mod form;
use form::tenths;

const KEPT: usize = 10;
const WAIT: u32 = 30 * 60;
/// Nobody hears thunder this late.
const LOST: u32 = 90;

struct State {
    /// Tenths of a second from flash to thunder, the newest last.
    log: [u16; KEPT],
    n: usize,
    flash: Option<u32>,
    thunder: u32,
    /// What the clock on the screen says.
    shown: u32,
    full: bool,
}

const EMPTY: State = State { log: [0; KEPT], n: 0, flash: None, thunder: 0, shown: 0, full: true };
static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    let now = (api.uptime_100us)();
    match ev {
        AppEvent::Enter => *s = EMPTY,
        AppEvent::Leave => (api.set_backlight_hold)(false),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: 5, kind: PRESS } => {
            if let Some(at) = s.flash.take() {
                if s.n == KEPT {
                    for i in 1..KEPT {
                        s.log[i - 1] = s.log[i];
                    }
                    s.n -= 1;
                }
                s.log[s.n] = (now.wrapping_sub(at) / 1000) as u16;
                s.n += 1;
                s.thunder = now;
            } else {
                s.flash = Some(now);
            }
            (api.set_backlight_hold)(s.flash.is_some());
            s.full = true;
        }
        AppEvent::Key { id: KEY_STAR, kind: SINGLE } => (s.flash, s.full) = (None, true),
        AppEvent::Key { id: KEY_MENU, kind: SINGLE } => *s = EMPTY,
        AppEvent::Tick { .. } => {
            if let Some(at) = s.flash {
                if now.wrapping_sub(at) / 10_000 >= LOST {
                    (s.flash, s.full) = (None, true);
                    (api.set_backlight_hold)(false);
                }
            }
        }
        AppEvent::Draw => draw(api, s, now),
        _ => {}
    }
    AppResult::Continue
}

fn draw(api: &Api, s: &mut State, now: u32) {
    let p = pal();
    let full = core::mem::replace(&mut s.full, false);
    if full {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"STORM", b"");
    }
    if let Some(at) = s.flash {
        let t = now.wrapping_sub(at) / 1000;
        if full || t != s.shown {
            s.shown = t;
            (api.fill_rect)(0, 42, W as u16, 18, p.bg);
            text_center(api, W / 2, 42, tenths(api, t, b" S").as_bytes(), p.accent, p.bg, F9);
            if full {
                text_center(api, W / 2, 24, b"LISTEN...", p.text, p.bg, F6);
                text_center(api, W / 2, 70, b"5 WHEN IT THUNDERS", p.text, p.bg, F6);
                text_center(api, W / 2, 84, b"* I HEARD NOTHING", p.dim, p.bg, F6);
            }
        }
        return;
    }
    if s.n == 0 {
        if full {
            text_center(api, W / 2, 34, b"5 WHEN YOU SEE A FLASH", p.text, p.bg, F6);
            text_center(api, W / 2, 48, b"5 AGAIN AT THE THUNDER", p.text, p.bg, F6);
            text_center(api, W / 2, 76, b"IF YOU CAN HEAR IT, IT", p.dim, p.bg, F6);
            text_center(api, W / 2, 87, b"CAN HIT YOU. GO INSIDE.", p.dim, p.bg, F6);
        }
        return;
    }
    let last = s.log[s.n - 1] as u32;
    if full {
        // Tenths of a second, over five for a mile and nearly three for a kilometer.
        text(api, 6, 17, tenths(api, (last * 2 + 5) / 10, b" MILES").as_bytes(), p.accent, p.bg, F9);
        text_right(api, 154, 21, tenths(api, (last + 1) / 3, b" KM").as_bytes(), p.text, p.bg, F6);
        let near = last < 300;
        text(api, 6, 37, if near { b"TAKE SHELTER NOW" } else { b"STAY CLOSE TO SHELTER" }, if near { p.alert } else { p.warn }, p.bg, F6);
        if s.n > 1 {
            let was = s.log[s.n - 2] as u32;
            let (word, color): (&[u8], u16) = if last + 10 < was { (b"COMING CLOSER", p.alert) } else if last > was + 10 { (b"MOVING AWAY", p.ok) } else { (b"ABOUT AS FAR AS BEFORE", p.dim) };
            text(api, 6, 48, word, color, p.bg, F6);
        }
        // Every strike as a bar. Taller is nearer.
        for i in 0..s.n {
            let v = (s.log[i] as i16).min(600);
            let h = 38 - v / 17;
            let x = 8 + i as i16 * 15;
            (api.fill_rect)(x, 101 - h, 11, h as u16, if v < 300 { p.alert } else { p.warn });
        }
        (api.fill_rect)(4, 101, 152, 1, p.line);
    }
    let since = now.wrapping_sub(s.thunder) / 10_000;
    if !full && since == s.shown {
        return;
    }
    s.shown = since;
    (api.fill_rect)(0, 105, W as u16, 10, p.bg);
    if since < WAIT {
        let left = WAIT - since;
        let zero: &[u8] = if left % 60 < 10 { b":0" } else { b":" };
        text(api, 6, 105, b"STAY INSIDE", p.text, p.bg, F6);
        text_right(api, 154, 105, Line::new().n(api, left / 60).s(zero).n(api, left % 60).as_bytes(), p.text, p.bg, F6);
    } else {
        text(api, 6, 105, b"30 MIN WITHOUT THUNDER", p.ok, p.bg, F6);
    }
    if full {
        text(api, 6, 116, b"5 NEXT FLASH  MENU CLEAR", p.dim, p.bg, F6);
    }
}
