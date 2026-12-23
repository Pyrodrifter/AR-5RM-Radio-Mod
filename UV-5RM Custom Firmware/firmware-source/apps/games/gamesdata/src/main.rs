//! GAMES DATA: the slot that holds the rest of the games in GAMES. Opened by itself it only says so.
#![no_std]
#![no_main]

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

static mut DRAWN: bool = false;

#[no_mangle]
pub extern "C" fn app_entry(api: &Api, ev: AppEvent) -> AppResult {
    match ev {
        AppEvent::Key { id: KEY_EXIT | KEY_MENU | 5, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Draw if !unsafe { DRAWN } => {
            unsafe { DRAWN = true };
            load_theme(api);
            let p = pal();
            bar(api, b"GAMES DATA");
            panel(api, &[(b"PART OF GAMES", p.accent), (b"OPEN GAMES TO PLAY.", p.text)]);
        }
        _ => {}
    }
    AppResult::Continue
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
