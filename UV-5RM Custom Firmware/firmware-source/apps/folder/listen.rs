//! Plays the home screen's channel, for apps that show something about what is heard.

use bf5rh_abi::Api;
use game_kit::{text, F6};

#[cfg(target_os = "none")]
#[path = "../rf_bus.rs"]
pub mod bus;

#[cfg(not(target_os = "none"))]
pub mod bus {
    #[allow(dead_code)]
    pub fn write(addr: u8, value: u16) {
        crate::sim_rf_write(addr, value);
    }
    pub fn read(addr: u8) -> u16 {
        crate::sim_rf_read(addr)
    }
}

#[inline(never)]
pub fn listen(api: &Api) {
    (api.set_modulation)(0);
    (api.set_bandwidth)((api.get_master_wide)());
    (api.set_subaudio_rx)(0);
    (api.set_sql_level)((api.settings_get)(0).clamp(1, 9) as u8);
    (api.set_rx_freq)((api.get_master_freq)());
    (api.enter_rx)();
    (api.set_backlight_hold)(true);
}

#[inline(never)]
pub fn stop(api: &Api) {
    (api.set_holds_rx)(false);
    (api.set_af_out)(false);
    (api.set_speaker)(false);
    (api.set_backlight_hold)(false);
}

/// The channel, and whether something is on it.
#[inline(never)]
pub fn status(api: &Api, y: i16, open: bool) {
    let p = app_theme::pal();
    let mut f = [0u8; 16];
    let len = ((api.fmt_freq)((api.get_master_freq)(), f.as_mut_ptr()) as usize).min(8);
    text(api, 8, y, &f[..len], p.accent, p.bg, F6);
    text(api, 110, y, if open { b" SIGNAL" } else { b"WAITING" }, if open { p.ok } else { p.dim }, p.bg, F6);
}
