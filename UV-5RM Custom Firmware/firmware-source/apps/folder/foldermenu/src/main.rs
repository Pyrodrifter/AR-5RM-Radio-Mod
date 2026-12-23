//! The list of an app folder: one package that holds several small apps, packed. Which
//! apps, and the name, come from the table in `source-changes/pack_folders.py`. The loader
//! of GAMES unpacks and starts the chosen one.
#![no_std]
#![no_main]

mod logic;

use bf5rh_abi::{Api, AppEvent, AppResult};

static mut API_PTR: *const Api = core::ptr::null();

#[no_mangle]
pub extern "C" fn app_entry(api: &Api, ev: AppEvent) -> AppResult {
    game_kit::load_theme(api);
    unsafe {
        API_PTR = api as *const Api;
    }
    logic::entry(api, ev)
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
