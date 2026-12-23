//! The first screen of TOOLBOX and MORSE: a list of the tools in the package.

use bf5rh_abi::{Api, AppEvent, AppResult, ListRow};
use game_kit::*;

static mut SEL: u8 = 0;
static mut DIRTY: bool = true;

/// Each item is a name and a word about it. Item n is segment n + 1.
pub fn menu(api: &Api, ev: AppEvent, title: &[u8], items: &[(&[u8], &[u8])]) -> AppResult {
    let (sel, dirty) = unsafe { (&mut *core::ptr::addr_of_mut!(SEL), &mut *core::ptr::addr_of_mut!(DIRTY)) };
    let n = items.len() as u8;
    match ev {
        AppEvent::Enter => {
            let mut b = [0u8; 1];
            if (api.handoff_read)(b.as_mut_ptr(), 1) == 1 && b[0] < n {
                *sel = b[0];
            }
            *dirty = true;
        }
        AppEvent::Key { id, kind } => match (id, kind) {
            (KEY_UP, PRESS | REPEAT) => {
                *sel = (*sel + n - 1) % n;
                *dirty = true;
            }
            (KEY_DOWN, PRESS | REPEAT) => {
                *sel = (*sel + 1) % n;
                *dirty = true;
            }
            // On key up, so the key's release can't reach the tool.
            (KEY_MENU, SINGLE) => return AppResult::Chain(*sel + 1),
            (1..=3, SINGLE) if id <= n => return AppResult::Chain(id),
            (KEY_EXIT, SINGLE) => return AppResult::Exit,
            _ => {}
        },
        AppEvent::Draw if *dirty => {
            *dirty = false;
            let mut rows = [ListRow { label: [0; 16], value: [0; 18], has_value: true, cursor: -1 }; 3];
            for (row, (name, word)) in rows.iter_mut().zip(items) {
                row.label[..name.len()].copy_from_slice(name);
                row.value[..word.len()].copy_from_slice(word);
            }
            (api.draw_list)(title.as_ptr(), title.len() as u16, rows.as_ptr(), n as u16, 0, *sel as u16, n as u16, false);
        }
        _ => {}
    }
    AppResult::Continue
}
