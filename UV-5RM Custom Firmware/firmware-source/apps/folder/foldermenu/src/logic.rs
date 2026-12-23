use bf5rh_abi::{Api, AppEvent, AppResult, ListRow};
use game_kit::*;

#[path = "../../../games/find.rs"]
mod find;
#[path = "../../../games/request.rs"]
mod request;
use request::Request;

const NAME: &[u8] = env!("FOLDER_NAME").as_bytes();
/// The apps' names, with a comma between them.
const ITEMS: &[u8] = env!("FOLDER_ITEMS").as_bytes();
const MOST: usize = 10;
const LOADER: u8 = 1;

/// The name as in the package's header.
const PADDED: [u8; 16] = {
    let mut b = [0; 16];
    let mut i = 0;
    while i < NAME.len() {
        b[i] = NAME[i];
        i += 1;
    }
    b
};

const N: u8 = {
    let (mut n, mut i) = (1, 0);
    while i < ITEMS.len() {
        n += (ITEMS[i] == b',') as u8;
        i += 1;
    }
    assert!(n as usize <= MOST);
    n
};

struct State {
    sel: u8,
    failed: bool,
    dirty: bool,
}

static mut STATE: State = State { sel: 0, failed: false, dirty: false };

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            // An app leaves its place in the list. The loader adds a 1 if it couldn't start one.
            let mut b = [0u8; 2];
            let got = (api.handoff_read)(b.as_mut_ptr(), 2);
            if got > 0 && b[0] < N {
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
        AppEvent::Key { id, kind } => {
            match (id, kind) {
                (KEY_UP, PRESS | REPEAT) => s.sel = (s.sel + N - 1) % N,
                (KEY_DOWN, PRESS | REPEAT) => s.sel = (s.sel + 1) % N,
                // On key up, so the key's release can't reach the app.
                (KEY_MENU | 0..=9, SINGLE) => {
                    if id != KEY_MENU {
                        // 0 is the tenth.
                        let id = if id == 0 { 10 } else { id };
                        if id > N {
                            return AppResult::Continue;
                        }
                        s.sel = id - 1;
                    }
                    if let Some(r) = find::item(api, &PADDED, &PADDED, s.sel) {
                        (api.handoff_write)(&r as *const Request as *const u8, request::SIZE);
                        return AppResult::Chain(LOADER);
                    }
                    s.failed = true;
                }
                (KEY_EXIT, SINGLE) => return AppResult::Exit,
                _ => return AppResult::Continue,
            }
            s.dirty = true;
        }
        AppEvent::Draw if s.dirty => {
            s.dirty = false;
            if s.failed {
                let p = pal();
                panel(api, &[(b"CAN'T OPEN IT", p.warn), (b"INSTALL THIS APP", p.text), (b"AGAIN FROM THE CPS.", p.text)]);
                return AppResult::Continue;
            }
            let mut rows = [ListRow { label: [0; 16], value: [0; 18], has_value: false, cursor: -1 }; MOST];
            let (mut row, mut at) = (0, 0);
            for &c in ITEMS {
                if c == b',' {
                    (row, at) = (row + 1, 0);
                } else if let Some(b) = rows.get_mut(row).and_then(|r| r.label.get_mut(at)) {
                    *b = c;
                    at += 1;
                }
            }
            (api.draw_list)(NAME.as_ptr(), NAME.len() as u16, rows.as_ptr(), N as u16, 0, s.sel as u16, N as u16, false);
        }
        _ => {}
    }
    AppResult::Continue
}
