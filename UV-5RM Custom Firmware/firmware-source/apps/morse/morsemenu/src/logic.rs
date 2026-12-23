//! MORSE: practice with the keypad, and a beacon for fox hunts.

use bf5rh_abi::{Api, AppEvent, AppResult};

#[path = "../../../toolmenu.rs"]
mod toolmenu;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    toolmenu::menu(api, ev, b"MORSE", &[(b"PRACTICE", b"SILENT"), (b"FOX BEACON", b"SENDS")])
}
