//! DICE: up to six dice with 4 to 100 sides, and a coin.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

/// Sides; 2 is the coin.
static KINDS: [u8; 8] = [6, 4, 8, 10, 12, 20, 100, 2];
const MOST: usize = 6;
/// How long they roll, and how often they change while they do.
const ROLL: u32 = 6_000;
const FLIP: u32 = 700;
const SIZE: i16 = 34;

struct State {
    kind: usize,
    count: usize,
    up: [u8; MOST],
    rolled: bool,
    rolling: u32,
    flip: u32,
    rng: Rng,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State {
    kind: 0,
    count: 2,
    up: [6; MOST],
    rolled: false,
    rolling: 0,
    flip: 0,
    rng: Rng::new(),
    full: true,
    dirty: true,
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    let kinds = KINDS.len();
    match ev {
        AppEvent::Enter => change(s, 0, 2),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS } => match id {
            KEY_UP => change(s, (s.kind + kinds - 1) % kinds, s.count),
            KEY_DOWN => change(s, (s.kind + 1) % kinds, s.count),
            1..=6 => change(s, s.kind, id as usize),
            KEY_MENU | 0 => {
                // The time of a key press is what makes it random.
                s.rng.seed(api);
                s.rolling = ROLL;
                s.flip = FLIP;
                s.rolled = true;
                s.full = true;
            }
            _ => {}
        },
        AppEvent::Tick { dt_100us } if s.rolling > 0 => {
            s.rolling = s.rolling.saturating_sub(dt_100us);
            s.flip += dt_100us;
            if s.flip >= FLIP || s.rolling == 0 {
                s.flip = 0;
                for up in &mut s.up {
                    *up = s.rng.below(KINDS[s.kind] as u32) as u8 + 1;
                }
                s.dirty = true;
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn change(s: &mut State, kind: usize, count: usize) {
    s.kind = kind;
    s.count = count;
    s.up = [KINDS[kind]; MOST];
    s.rolled = false;
    s.rolling = 0;
    s.full = true;
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let sides = KINDS[s.kind];
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        let kind = Line::new().n(api, s.count as u32);
        let kind = if sides == 2 { kind.s(if s.count == 1 { b" COIN" } else { b" COINS" }) } else { kind.s(b" D").n(api, sides as u32) };
        title(api, b"DICE", kind.as_bytes());
        text(api, 2, H - 11, b"MENU ROLL 1-6 DICE  ARROWS", p.dim, p.bg, F6);
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    let first = s.count.min(3);
    let mut total = 0;
    for i in 0..s.count {
        let (line, along, in_line) = if i < 3 { (0, i, first) } else { (1, i - 3, s.count - 3) };
        let x = W / 2 - (in_line as i16 * (SIZE + 8) - 8) / 2 + along as i16 * (SIZE + 8);
        let y = if s.count > 3 { 18 + line * (SIZE + 5) } else { 36 };
        die(api, x, y, sides, s.up[i], s.rolling > 0);
        total += if sides == 2 { u32::from(s.up[i] == 1) } else { s.up[i] as u32 };
    }
    (api.fill_rect)(0, 97, W as u16, 18, p.bg);
    if s.rolled && s.rolling == 0 {
        let line = if sides == 2 { Line::new().n(api, total).s(b" HEADS") } else { Line::new().s(b"TOTAL ").n(api, total) };
        text_center(api, W / 2, 97, line.as_bytes(), p.accent, p.bg, F9);
    }
}

fn die(api: &Api, x: i16, y: i16, sides: u8, up: u8, rolling: bool) {
    let p = pal();
    let (bg, ink) = if rolling { (p.card_hi, p.dim) } else { (p.text, p.bg) };
    (api.fill_rect)(x + 1, y, SIZE as u16 - 2, SIZE as u16, bg);
    (api.fill_rect)(x, y + 1, SIZE as u16, SIZE as u16 - 2, bg);
    let mid = x + SIZE / 2;
    if sides == 6 {
        // Spots, on a grid of three by three.
        let rows: [u16; 6] = [0o020, 0o104, 0o124, 0o505, 0o525, 0o555];
        for i in 0..9 {
            if rows[up as usize - 1] >> i & 1 != 0 {
                (api.fill_rect)(x + 5 + i % 3 * 9, y + 5 + i / 3 * 9, 6, 6, ink);
            }
        }
    } else if sides == 2 {
        text_center(api, mid, y + 8, if up == 1 { b"H" } else { b"T" }, ink, bg, F9);
    } else {
        let n = Num::new(api, up as u32);
        text_center(api, mid, y + 8, n.as_bytes(), ink, bg, F9);
    }
}
