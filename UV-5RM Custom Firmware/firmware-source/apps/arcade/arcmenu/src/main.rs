//! ARCADE: the game list. Segments 1-3 are the games.
#![no_std]
#![no_main]

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::Entry;

static GAMES: [Entry; 3] = [
    Entry { name: b"SNAKE II", id: 1, time: false },
    Entry { name: b"SPACE IMPACT", id: 2, time: false },
    Entry { name: b"RAPID ROLL", id: 3, time: false },
];

static mut API_PTR: *const Api = core::ptr::null();

#[no_mangle]
pub extern "C" fn app_entry(api: &Api, ev: AppEvent) -> AppResult {
    game_kit::load_theme(api);
    unsafe {
        API_PTR = api as *const Api;
    }
    game_kit::menu(api, ev, b"ARCADE", b"ARCADE", &GAMES)
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    unsafe {
        let ptr = API_PTR;
        if !ptr.is_null() {
            ((*ptr).app_fault)(0);
        }
    }
    loop {}
}
