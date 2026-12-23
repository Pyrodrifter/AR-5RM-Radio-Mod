//! COUNTER: four counters, for people at a gate, laps, or the score of a game. They start
//! again at 0 when the app is closed.

use app_theme::{row, title};
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const N: usize = 4;
const MOST: u32 = 99_999;
const ROW_Y: i16 = 16;
const ROW_H: i16 = 23;

struct State {
    count: [u32; N],
    at: usize,
    full: bool,
    dirty: bool,
}

const EMPTY: State = State { count: [0; N], at: 0, full: true, dirty: true };

static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => *s = EMPTY,
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind } => {
            let mut add = false;
            match (id, kind) {
                (KEY_UP, PRESS | REPEAT) => s.at = (s.at + N - 1) % N,
                (KEY_DOWN, PRESS | REPEAT) => s.at = (s.at + 1) % N,
                (1..=4, PRESS) => {
                    s.at = id as usize - 1;
                    add = true;
                }
                (KEY_MENU | 5, PRESS) => add = true,
                (0, PRESS | REPEAT) => s.count[s.at] = s.count[s.at].saturating_sub(1),
                // Held, so that a bump can't clear it.
                (KEY_POUND, LONG) => s.count[s.at] = 0,
                _ => return AppResult::Continue,
            }
            if add {
                s.count[s.at] = (s.count[s.at] + 1).min(MOST);
            }
            s.dirty = true;
        }
        AppEvent::Draw if s.dirty => {
            s.dirty = false;
            draw(api, s);
        }
        _ => {}
    }
    AppResult::Continue
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        text(api, 2, H - 11, b"1-4 ADD  0 LESS  HOLD # 0", p.dim, p.bg, F6);
    }
    let total = Line::new().s(b"ALL ").n(api, s.count.iter().sum());
    title(api, b"COUNTER", total.as_bytes());
    for i in 0..N {
        let y = ROW_Y + i as i16 * ROW_H;
        let bg = row(api, y, ROW_H as u16 - 1, i == s.at);
        text(api, 10, y + 2, &b"1234"[i..=i], p.accent, bg, F9);
        let n = Num::new(api, s.count[i]);
        text_right(api, 148, y + 2, n.as_bytes(), if s.count[i] > 0 { p.text } else { p.dim }, bg, F9);
    }
}
