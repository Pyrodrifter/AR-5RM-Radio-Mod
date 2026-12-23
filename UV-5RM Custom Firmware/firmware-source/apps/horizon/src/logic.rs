//! HORIZON: how far a VHF or UHF signal can reach over open ground, from the height of both
//! antennas. Miles are the square root of twice the height in feet, which has the usual
//! bending of radio waves in it. Hills, trees and buildings make it less.

use app_theme::{row, title};
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const MOST: u32 = 99_999;

/// Tenths of a mile, for a height in feet.
pub fn reach(feet: u32) -> u32 {
    let v = feet * 200;
    let mut r = 0;
    let mut bit = 1 << 12;
    while bit > 0 {
        if (r + bit) * (r + bit) <= v {
            r += bit;
        }
        bit /= 2;
    }
    // To the nearest.
    r + u32::from(v - r * r > r)
}

struct State {
    feet: [u32; 2],
    on: usize,
    new: bool,
    full: bool,
    dirty: bool,
}

const EMPTY: State = State { feet: [6, 100], on: 0, new: true, full: true, dirty: true };
static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => *s = EMPTY,
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: SINGLE } => {
            let feet = &mut s.feet[s.on];
            match id {
                0..=9 => {
                    let more = if s.new { 0 } else { *feet * 10 } + id as u32;
                    if more <= MOST {
                        *feet = more;
                    }
                    s.new = false;
                }
                KEY_POUND => {
                    *feet /= 10;
                    s.new = false;
                }
                KEY_UP | KEY_DOWN | KEY_MENU => (s.on, s.new) = (1 - s.on, true),
                _ => {}
            }
            s.dirty = true;
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn tenths(api: &Api, v: u32, unit: &[u8]) -> Line {
    Line::new().n(api, v / 10).s(b".").n(api, v % 10).s(unit)
}

/// The ground bends down to both sides of the middle.
fn ground(x: i16) -> i16 {
    104 + ((x - 80) as i32 * (x - 80) as i32 / 800) as i16
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"HORIZON", b"FEET");
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    for (i, name) in [b"YOUR ANTENNA" as &[u8], b"THEIR ANTENNA"].into_iter().enumerate() {
        let y = 17 + i as i16 * 17;
        let bg = row(api, y, 16, i == s.on);
        text(api, 10, y + 3, name, p.dim, bg, F6);
        text_right(api, 152, y + 3, Num::new(api, s.feet[i]).as_bytes(), p.text, bg, F6);
    }
    let miles = reach(s.feet[0]) + reach(s.feet[1]);
    (api.fill_rect)(0, 52, W as u16, 76, p.bg);
    text(api, 8, 54, tenths(api, miles, b" MILES").as_bytes(), p.accent, p.bg, F9);
    text_right(api, 152, 58, tenths(api, (miles * 1609 + 500) / 1000, b" KM").as_bytes(), p.text, p.bg, F6);
    for x in (0..W).step_by(2) {
        let y = ground(x);
        (api.fill_rect)(x, y, 2, (H - y) as u16, p.card_hi);
    }
    // Two masts, taller with the height, and the way between them.
    let tall = |feet: u32| 4 + (reach(feet) as i16 / 8).min(22);
    let (a, b) = (ground(12) - tall(s.feet[0]), ground(148) - tall(s.feet[1]));
    (api.draw_line)(12, a, 148, b, p.line);
    (api.fill_rect)(12, a, 2, (ground(12) - a) as u16, p.text);
    (api.fill_rect)(147, b, 2, (ground(148) - b) as u16, p.text);
    (api.fill_rect)(11, a, 4, 2, p.accent);
    (api.fill_rect)(146, b, 4, 2, p.accent);
}
