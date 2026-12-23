use bf5rh_abi::{Api, AppEvent, AppResult, ListRow};
use game_kit::*;

#[path = "../../find.rs"]
mod find;
#[path = "../../request.rs"]
mod request;
use request::Request;

const GAMES: usize = 15;
const LOADER: u8 = 1;

const fn game(id: u8, name: &'static [u8], time: bool) -> Entry {
    Entry { name, id, time }
}

/// In the order of `GAMES` in `source-changes/pack_games.py`.
static LIST: [Entry; GAMES] = [
    game(1, b"SNAKE II", false),
    game(2, b"SPACE IMPACT", false),
    game(3, b"RAPID ROLL", false),
    game(4, b"BREAKOUT", false),
    game(5, b"INVADERS", false),
    game(6, b"ROAD HOPPER", false),
    game(7, b"BLOCKS", false),
    game(8, b"MINESWEEPER", true),
    game(9, b"2048", false),
    game(10, b"FOUR IN A ROW", false),
    game(11, b"REVERSI", false),
    game(12, b"CHECKERS", false),
    game(13, b"SOLITAIRE", true),
    game(14, b"SUDOKU", false),
    game(15, b"CODE BREAKER", false),
];

struct State {
    sel: u8,
    failed: bool,
    dirty: bool,
}

static mut STATE: State = State { sel: 0, failed: false, dirty: false };

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    let n = GAMES as u8;
    match ev {
        AppEvent::Enter => {
            // A game leaves its place in the list. The loader adds a 1 if it couldn't start one.
            let mut b = [0u8; 2];
            let got = (api.handoff_read)(b.as_mut_ptr(), 2);
            if got > 0 && b[0] < n {
                s.sel = b[0];
                s.failed = got == 2 && b[1] == 1;
            }
            s.dirty = true;
        }
        // Back to the list, through the firmware so that it draws all of it again.
        AppEvent::Key { kind: SINGLE, .. } if s.failed => {
            (api.handoff_write)(&s.sel, 1);
            return AppResult::Chain(0);
        }
        AppEvent::Key { .. } if s.failed => {}
        AppEvent::Key { id, kind } => match (id, kind) {
            (KEY_UP | 2, PRESS | REPEAT) => {
                s.sel = (s.sel + n - 1) % n;
                s.dirty = true;
            }
            (KEY_DOWN | 8, PRESS | REPEAT) => {
                s.sel = (s.sel + 1) % n;
                s.dirty = true;
            }
            // On key up, so the key's release can't reach the game.
            (KEY_MENU | 5, SINGLE) => match find::item(api, b"GAMES\0\0\0\0\0\0\0\0\0\0\0", b"GAMES DATA\0\0\0\0\0\0", s.sel) {
                Some(r) => {
                    (api.handoff_write)(&r as *const Request as *const u8, request::SIZE);
                    return AppResult::Chain(LOADER);
                }
                None => {
                    s.failed = true;
                    s.dirty = true;
                }
            },
            (KEY_EXIT, SINGLE) => return AppResult::Exit,
            _ => {}
        },
        AppEvent::Draw if s.dirty => {
            s.dirty = false;
            if s.failed {
                let p = pal();
                panel(api, &[
                    (b"CAN'T OPEN IT", p.warn),
                    (b"GAMES AND GAMES DATA", p.text),
                    (b"GO TOGETHER. INSTALL", p.text),
                    (b"BOTH FROM THE CPS.", p.text),
                ]);
                return AppResult::Continue;
            }
            let mut best = [0; scores::IDS];
            let have = scores::load(api, b"GAMES", &mut best);
            let mut rows = [ListRow { label: [0; 16], value: [0; 18], has_value: true, cursor: -1 }; GAMES];
            for (row, g) in rows.iter_mut().zip(&LIST) {
                fill_row(api, row, g, have, &best);
            }
            (api.draw_list)(b"GAMES".as_ptr(), 5, rows.as_ptr(), n as u16, 0, s.sel as u16, n as u16, false);
        }
        _ => {}
    }
    AppResult::Continue
}
