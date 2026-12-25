//! SERIAL: what the programming cable's port can do besides programming.

use bf5rh_abi::{Api, AppEvent, AppResult};

#[path = "../../../toolmenu.rs"]
mod toolmenu;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    toolmenu::menu(api, ev, b"SERIAL", &[(b"PC CONTROL", b"RIGCTL"), (b"GPS", b"NMEA")])
}
