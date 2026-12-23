//! ECHO: four pads light up in a pattern, and you repeat it on 2 4 6 8. Every round adds one.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const PAD_W: u16 = 44;
const PAD_H: u16 = 30;
/// Key, place and color.
pub static PADS: [(u8, i16, i16, u16); 4] =
    [(2, 58, 17, 0xF9A6), (4, 10, 49, 0xFEA0), (6, 106, 49, 0x3D9F), (8, 58, 81, 0x3F0A)];
const MOST: usize = 99;

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    /// A moment before the pattern.
    Rest,
    Watch,
    Turn,
    Over,
}

struct State {
    pattern: [u8; MOST],
    len: usize,
    at: usize,
    phase: Phase,
    time: u32,
    /// The pad that's lit, from 1; 0 is none.
    lit: u8,
    best: usize,
    rng: Rng,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State {
    pattern: [0; MOST],
    len: 0,
    at: 0,
    phase: Phase::Ready,
    time: 0,
    lit: 0,
    best: 0,
    rng: Rng::new(),
    full: true,
    dirty: true,
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.best = 0;
            s.len = 0;
            go(s, Phase::Ready);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: KEY_MENU, kind: PRESS } if matches!(s.phase, Phase::Ready | Phase::Over) => {
            s.rng.seed(api);
            s.len = 0;
            longer(s);
        }
        AppEvent::Key { id, kind: PRESS } if s.phase == Phase::Turn => {
            let Some(pad) = PADS.iter().position(|p| p.0 == id) else { return AppResult::Continue };
            s.lit = pad as u8 + 1;
            s.dirty = true;
            if s.pattern[s.at] != pad as u8 {
                s.best = s.best.max(s.len - 1);
                go(s, Phase::Over);
            } else {
                s.at += 1;
                if s.at == s.len {
                    if s.len == MOST {
                        s.best = MOST;
                        go(s, Phase::Over);
                    } else {
                        longer(s);
                    }
                }
            }
        }
        AppEvent::Key { kind: RELEASE, .. } if s.phase != Phase::Watch => light(s, 0),
        AppEvent::Tick { dt_100us } => {
            s.time += dt_100us;
            // Faster as it gets longer.
            let on = 4_500 - (s.len as u32).min(20) * 130;
            match s.phase {
                Phase::Rest if s.time > 7_000 => go(s, Phase::Watch),
                Phase::Watch => {
                    if s.time >= on + 1_500 {
                        s.time = 0;
                        s.at += 1;
                        if s.at == s.len {
                            go(s, Phase::Turn);
                            return AppResult::Continue;
                        }
                    }
                    let pad = if s.time < on { s.pattern[s.at] + 1 } else { 0 };
                    light(s, pad);
                }
                _ => {}
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn light(s: &mut State, pad: u8) {
    s.dirty |= s.lit != pad;
    s.lit = pad;
}

fn go(s: &mut State, phase: Phase) {
    s.phase = phase;
    s.time = 0;
    s.at = 0;
    s.full = true;
    if phase != Phase::Rest && phase != Phase::Over {
        s.lit = 0;
    }
}

/// One more pad at the end, and the pattern from the start.
fn longer(s: &mut State) {
    s.pattern[s.len] = s.rng.below(4) as u8;
    s.len += 1;
    go(s, Phase::Rest);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        let first = s.phase == Phase::Ready || s.phase == Phase::Rest && s.len == 1;
        if first {
            (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        }
        title(api, b"ECHO", Line::new().s(b"BEST ").n(api, s.best as u32).as_bytes());
        (api.fill_rect)(0, 113, W as u16, 15, p.bg);
        let (say, color): (&[u8], u16) = match s.phase {
            Phase::Ready => (b"MENU START", p.dim),
            Phase::Rest | Phase::Watch => (b"WATCH", p.dim),
            Phase::Turn => (b"YOUR TURN: 2 4 6 8", p.accent),
            Phase::Over => (b"WRONG ONE  MENU AGAIN", p.alert),
        };
        text_center(api, W / 2, H - 11, say, color, p.bg, F6);
        (api.fill_rect)(62, 49, 36, 30, p.bg);
        let score = if s.phase == Phase::Over { s.len - 1 } else { s.len };
        text_center(api, W / 2, 55, Num::new(api, score as u32).as_bytes(), p.text, p.bg, F9);
        s.dirty = true;
    }
    if core::mem::replace(&mut s.dirty, false) {
        for (i, &(key, x, y, color)) in PADS.iter().enumerate() {
            let lit = s.lit as usize == i + 1;
            // A quarter as bright when it's off.
            let color = if lit { color } else { color >> 2 & 0x39E7 };
            (api.fill_rect)(x, y, PAD_W, PAD_H, color);
            text_center(api, x + PAD_W as i16 / 2, y + 6, &[b'0' + key], if lit { 0 } else { p.text }, color, F9);
        }
    }
}
