//! PACE COUNT: how far you've walked, from your steps, like the beads on a cord. Count every
//! second step (each time the same foot lands), or press the up arrow for every 100 metres.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

struct State {
    paces: u32,
    /// Paces in 100 metres. People need 55 to 75.
    per: u32,
    set: bool,
    new: bool,
    full: bool,
    dirty: bool,
}

const EMPTY: State = State { paces: 0, per: 65, set: false, new: true, full: true, dirty: true };
static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => *s = EMPTY,
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: KEY_MENU, kind: SINGLE } => {
            if s.set && s.per < 20 {
                s.per = 65;
            }
            (s.set, s.new, s.full) = (!s.set, true, true);
        }
        AppEvent::Key { id, kind: PRESS } if s.set => {
            match id {
                0..=9 => {
                    let more = if s.new { 0 } else { s.per * 10 } + id as u32;
                    if more <= 200 {
                        s.per = more;
                    }
                }
                KEY_POUND => s.per /= 10,
                _ => return AppResult::Continue,
            }
            (s.new, s.dirty) = (false, true);
        }
        AppEvent::Key { id, kind } => {
            match (id, kind) {
                (5, PRESS) => s.paces += 1,
                (KEY_UP, PRESS) => s.paces += s.per,
                (KEY_DOWN, PRESS) => s.paces = s.paces.saturating_sub(1),
                (0, LONG) => s.paces = 0,
                _ => return AppResult::Continue,
            }
            s.paces = s.paces.min(99_999);
            s.dirty = true;
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let mid = W / 2;
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"PACE COUNT", b"");
        let help: [&[u8]; 2] = if s.set { [b"0-9 # YOUR NUMBER", b"MENU DONE"] } else { [b"5 A PACE   DOWN TAKE BACK", b"UP 100 M   HOLD 0 RESTART"] };
        text(api, 5, 105, help[0], p.dim, p.bg, F6);
        text(api, 5, 116, help[1], p.dim, p.bg, F6);
        if s.set {
            text_center(api, mid, 24, b"PACES IN 100 METERS", p.text, p.bg, F6);
            text_center(api, mid, 72, b"WALK 100 M AND COUNT EVERY", p.dim, p.bg, F6);
            text_center(api, mid, 83, b"TIME YOUR LEFT FOOT LANDS", p.dim, p.bg, F6);
        }
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    if s.set {
        (api.fill_rect)(0, 42, W as u16, 18, p.bg);
        text_center(api, mid, 42, Num::new(api, s.per).as_bytes(), p.accent, p.bg, F9);
        return;
    }
    let meters = s.paces * 100 / s.per;
    (api.fill_rect)(0, 18, W as u16, 32, p.bg);
    text_center(api, mid, 18, Line::new().n(api, meters).s(b" M").as_bytes(), p.accent, p.bg, F9);
    // Hundredths of a mile, to the nearest.
    let miles = (meters * 1000 + 8047) / 16093;
    let zero: &[u8] = if miles % 100 < 10 { b".0" } else { b"." };
    text(api, 8, 39, Line::new().n(api, miles / 100).s(zero).n(api, miles % 100).s(b" MILES").as_bytes(), p.text, p.bg, F6);
    text_right(api, 152, 39, Line::new().n(api, s.paces).s(b" PACES").as_bytes(), p.text, p.bg, F6);
    // The beads: kilometers above, hundreds of meters below.
    for (y, name, n) in [(58, b"KM" as &[u8], meters / 1000 % 10), (80, b"100M", meters / 100 % 10)] {
        text(api, 4, y - 5, name, p.dim, p.bg, F6);
        (api.fill_rect)(32, y - 1, 124, 2, p.line);
        for i in 0..9 {
            // Beads that count lie at the left, the others at the right.
            let on = i < n as i16;
            let x = if on { 38 } else { 54 } + i * 12;
            (api.fill_rect)(x - 6 - 16 * (!on) as i16, y - 6, 16, 12, p.bg);
        }
        (api.fill_rect)(32, y - 1, 124, 2, p.line);
        for i in 0..9 {
            let on = i < n as i16;
            let x = if on { 38 } else { 54 } + i * 12;
            (api.draw_circle)(x, y, 5, if on { p.accent } else { p.card_hi }, true);
        }
    }
}
