//! AIR SIGNALS: what to lay out on the ground for an aircraft. The shapes and meanings are
//! those of ICAO Annex 12, for people who need help and for the teams that look for them.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/wrap.rs"]
mod wrap;

type Stroke = (u8, u8, u8, u8);

/// Strokes on a field of 40 by 20, and what they say. The first five are for survivors.
pub static SIGNS: [(&[Stroke], &[u8]); 12] = [
    (&[(13, 0, 20, 20), (27, 0, 20, 20)], b"WE NEED HELP"),
    (&[(11, 1, 29, 19), (29, 1, 11, 19)], b"WE NEED MEDICAL HELP"),
    (&[(13, 20, 13, 0), (13, 0, 27, 20), (27, 20, 27, 0)], b"NO"),
    (&[(12, 0, 20, 10), (28, 0, 20, 10), (20, 10, 20, 20)], b"YES"),
    (&[(20, 20, 20, 0), (20, 0, 15, 6), (20, 0, 25, 6)], b"WE ARE GOING THIS WAY"),
    (&[(5, 0, 5, 20), (5, 20, 13, 20), (16, 0, 16, 20), (16, 20, 24, 20), (27, 0, 27, 20), (27, 20, 35, 20)], b"OPERATION COMPLETED"),
    (&[(9, 0, 9, 15), (9, 15, 18, 15), (22, 0, 22, 15), (22, 15, 31, 15), (6, 20, 34, 20)], b"WE HAVE FOUND ALL PERSONNEL"),
    (&[(4, 10, 36, 10), (14, 2, 14, 18), (26, 2, 26, 18)], b"WE HAVE FOUND ONLY SOME PERSONNEL"),
    (&[(4, 2, 18, 18), (18, 2, 4, 18), (22, 2, 36, 18), (36, 2, 22, 18)], b"WE CAN'T CONTINUE. RETURNING TO BASE"),
    (&[(2, 10, 38, 10), (8, 9, 28, 2), (28, 2, 22, 1), (28, 2, 25, 7), (32, 11, 12, 18), (12, 18, 18, 19), (12, 18, 15, 13)],
        b"WE ARE IN TWO GROUPS. EACH GOES THE WAY SHOWN"),
    (&[(2, 10, 17, 10), (17, 10, 11, 5), (17, 10, 11, 15), (23, 10, 38, 10), (38, 10, 32, 5), (38, 10, 32, 15)],
        b"WE HEARD THAT THE AIRCRAFT IS THIS WAY"),
    (&[(4, 20, 4, 0), (4, 0, 17, 20), (17, 20, 17, 0), (23, 20, 23, 0), (23, 0, 36, 20), (36, 20, 36, 0)],
        b"NOTHING FOUND. WE WILL GO ON SEARCHING"),
];

struct State {
    at: usize,
    full: bool,
}

static mut STATE: State = State { at: 0, full: true };

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => (s.at, s.full) = (0, true),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS | REPEAT } => {
            let n = SIGNS.len();
            s.at = match id {
                KEY_UP | 2 | 4 => (s.at + n - 1) % n,
                KEY_DOWN | 8 | 6 | 5 => (s.at + 1) % n,
                // From the survivors' to the teams' and back.
                KEY_MENU => if s.at < 5 { 5 } else { 0 },
                _ => return AppResult::Continue,
            };
            s.full = true;
        }
        AppEvent::Draw if s.full => {
            s.full = false;
            let p = pal();
            (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
            let page = Line::new().n(api, s.at as u32 + 1).s(b"/").n(api, SIGNS.len() as u32);
            title(api, b"AIR SIGNALS", page.as_bytes());
            text(api, 6, 17, if s.at < 5 { b"IF YOU NEED RESCUE" } else { b"FOR RESCUE TEAMS" }, p.dim, p.bg, F6);
            let (strokes, words) = SIGNS[s.at];
            for &(x0, y0, x1, y1) in strokes {
                let [x0, y0, x1, y1] = [x0, y0, x1, y1].map(|v| v as i16 * 5 / 2);
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, -1), (2, 0), (0, 2)] {
                    (api.draw_line)(30 + x0 + dx, 32 + y0 + dy, 30 + x1 + dx, 32 + y1 + dy, p.accent);
                }
            }
            wrap::wrapped(api, 6, 92, 25, words, p.text, p.bg);
            text(api, 6, 117, b"8 FEET LONG OR MORE", p.dim, p.bg, F6);
        }
        _ => {}
    }
    AppResult::Continue
}
