//! TOOLBOX: timers, a calculator for antennas and power, and a guide to the bands.

use bf5rh_abi::{Api, AppEvent, AppResult};

#[path = "../../../toolmenu.rs"]
mod toolmenu;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    toolmenu::menu(api, ev, b"TOOLBOX", &[(b"TIMERS", b""), (b"CALCULATOR", b""), (b"BAND GUIDE", b"")])
}
