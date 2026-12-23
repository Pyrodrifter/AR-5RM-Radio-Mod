//! SWITCHES: put out all the lights. A switch flips its own light and the ones next to it.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

pub const X: i16 = 8;
pub const Y: i16 = 17;
pub const CELL: i16 = 19;

/// The lights after switch `i`.
pub fn press(lights: u32, i: usize) -> u32 {
    let mut flip = 1 << i | 1 << (i + 5) | (1 << i) >> 5;
    if i % 5 > 0 {
        flip |= 1 << (i - 1);
    }
    if i % 5 < 4 {
        flip |= 1 << (i + 1);
    }
    (lights ^ flip) & 0x1FF_FFFF
}

struct State {
    level: u32,
    first: u32,
    lights: u32,
    at: usize,
    moves: u32,
    rng: Rng,
    full: bool,
    dirty: bool,
}

static mut STATE: State =
    State { level: 1, first: 0, lights: 0, at: 12, moves: 0, rng: Rng::new(), full: true, dirty: true };

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            s.at = 12;
            s.level = 0;
            next(api, s);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS | REPEAT } if s.lights != 0 && Dir::of_key(id).is_some() => {
            if let Some(d) = Dir::of_key(id) {
                let (x, y) = (s.at as i16 % 5 + d.dx(), s.at as i16 / 5 + d.dy());
                if (0..5).contains(&x) && (0..5).contains(&y) {
                    s.at = (y * 5 + x) as usize;
                }
            }
            s.dirty = true;
        }
        AppEvent::Key { id: KEY_MENU, kind: PRESS } if s.lights == 0 => next(api, s),
        AppEvent::Key { id: 5 | KEY_MENU, kind: PRESS } if s.lights != 0 => {
            s.lights = press(s.lights, s.at);
            s.moves += 1;
            s.dirty = true;
            s.full |= s.lights == 0;
        }
        AppEvent::Key { id: KEY_STAR, kind: PRESS } => {
            s.lights = s.first;
            s.moves = 0;
            s.full = true;
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

/// The next level: lights that a few switches made, so the same ones put them out.
fn next(api: &Api, s: &mut State) {
    s.level += 1;
    s.rng.seed(api);
    while s.lights == 0 {
        let mut used = 0u32;
        while used.count_ones() < (s.level + 2).min(15) {
            let i = s.rng.below(25) as usize;
            if used >> i & 1 == 0 {
                used |= 1 << i;
                s.lights = press(s.lights, i);
            }
        }
    }
    s.first = s.lights;
    s.moves = 0;
    s.full = true;
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"SWITCHES", Line::new().s(b"LEVEL ").n(api, s.level).as_bytes());
        let solved = s.lights == 0;
        text(api, 108, 72, b"* START", p.dim, p.bg, F6);
        text(api, 108, 84, b"  AGAIN", p.dim, p.bg, F6);
        if solved {
            text(api, 108, 20, b"SOLVED!", p.ok, p.bg, F6);
        }
        text(api, 8, H - 11, if solved { b"MENU NEXT LEVEL" } else { b"2 4 6 8 MOVE  5 SWITCH" }, p.dim, p.bg, F6);
        s.dirty = true;
    }
    if core::mem::replace(&mut s.dirty, false) {
        for i in 0..25 {
            let (x, y) = (X + i % 5 * CELL, Y + i / 5 * CELL);
            let at = i as usize == s.at && s.lights != 0;
            (api.fill_rect)(x, y, CELL as u16 - 1, CELL as u16 - 1, if at { p.text } else { p.bg });
            (api.fill_rect)(x + 2, y + 2, CELL as u16 - 5, CELL as u16 - 5, if s.lights >> i & 1 != 0 { p.accent } else { p.card_hi });
        }
        (api.fill_rect)(108, 40, 50, 24, p.bg);
        text(api, 108, 40, b"MOVES", p.dim, p.bg, F6);
        text(api, 108, 51, Num::new(api, s.moves).as_bytes(), p.text, p.bg, F6);
    }
}
