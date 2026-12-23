//! TONE CODES: what the "privacy codes" of family radios really are, so that this radio can
//! talk with them. Type the code on their radio and set the tone shown here on the channel.
//! The numbers are Motorola's (repeater-builder.com, "Talkabout privacy codes").

use app_theme::{row, title};
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

/// Codes 1 to 38, in tenths of a hertz.
static CTCSS: [u16; 38] = [
    670, 719, 744, 770, 797, 825, 854, 885, 915, 948, 974, 1000, 1035, 1072,
    1109, 1148, 1188, 1230, 1273, 1318, 1365, 1413, 1462, 1514, 1567, 1622, 1679, 1738,
    1799, 1862, 1928, 2035, 2107, 2181, 2257, 2336, 2418, 2503,
];
/// Codes 39 to 121: digital codes, by their usual three digits.
static DCS: [u16; 83] = [
    23, 25, 26, 31, 32, 43, 47, 51, 54, 65, 71, 72, 73, 74,
    114, 115, 116, 125, 131, 132, 134, 143, 152, 155, 156, 162, 165, 172,
    174, 205, 223, 226, 243, 244, 245, 251, 261, 263, 265, 271, 306, 311,
    315, 331, 343, 346, 351, 364, 365, 371, 411, 412, 413, 423, 431, 432,
    445, 464, 465, 466, 503, 506, 516, 532, 546, 565, 606, 612, 624, 627,
    631, 632, 654, 662, 664, 703, 712, 723, 731, 732, 734, 743, 754,
];
pub const LAST: usize = CTCSS.len() + DCS.len();
const ROWS: usize = 4;
const LIST_Y: i16 = 62;

/// A code's tone as text, like "100.0 HZ" or "DCS 023".
pub fn tone(api: &Api, code: usize) -> Line {
    if code <= CTCSS.len() {
        let t = CTCSS[code - 1] as u32;
        return Line::new().n(api, t / 10).s(b".").n(api, t % 10).s(b" HZ");
    }
    let d = DCS[code - 1 - CTCSS.len()] as u32;
    Line::new().s(b"DCS ").n(api, d / 100).n(api, d / 10 % 10).n(api, d % 10)
}

struct State {
    code: usize,
    /// Typing goes on with the next digit for a while.
    left: u32,
    full: bool,
    dirty: bool,
}

const EMPTY: State = State { code: 1, left: 0, full: true, dirty: true };
static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => *s = EMPTY,
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: id @ 0..=9, kind: SINGLE } => {
            let more = if s.left > 0 { s.code * 10 + id as usize } else { id as usize };
            let new = if more <= LAST { more } else { id as usize };
            if new > 0 {
                (s.code, s.left, s.dirty) = (new, 15_000, true);
            }
        }
        AppEvent::Key { id: KEY_UP, kind: SINGLE | REPEAT } => go(s, LAST - 1),
        AppEvent::Key { id: KEY_DOWN, kind: SINGLE | REPEAT } => go(s, 1),
        AppEvent::Tick { dt_100us } => s.left = s.left.saturating_sub(dt_100us),
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn go(s: &mut State, by: usize) {
    s.code = (s.code - 1 + by) % LAST + 1;
    (s.left, s.dirty) = (0, true);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"TONE CODES", b"");
        text(api, 8, H - 11, b"0-9 TYPE THE CODE", p.dim, p.bg, F6);
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    let bg = row(api, 17, 40, true);
    text(api, 10, 20, Line::new().s(b"CODE ").n(api, s.code as u32).as_bytes(), p.text, bg, F9);
    text_right(api, 152, 20, tone(api, s.code).as_bytes(), p.accent, bg, F9);
    let what: &[u8] = if s.code <= CTCSS.len() { b"SET IT AS CTCSS" } else { b"SET IT AS DCS, NORMAL" };
    text(api, 10, 42, what, p.dim, bg, F6);
    for i in 0..ROWS {
        let code = (s.code + i) % LAST + 1;
        let y = LIST_Y + i as i16 * 13;
        (api.fill_rect)(8, y, 146, 10, p.bg);
        text(api, 10, y, Num::new(api, code as u32).as_bytes(), p.dim, p.bg, F6);
        text_right(api, 152, y, tone(api, code).as_bytes(), p.text, p.bg, F6);
    }
}
