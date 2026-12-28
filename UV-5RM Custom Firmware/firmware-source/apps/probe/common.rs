//! Shared by the three parts of PROBE. Not every part uses all of it.
#![allow(dead_code)]

use bf5rh_abi::Api;
use core::ptr::{read_volatile, write_volatile};
use game_kit::*;

#[path = "../rf_bus.rs"]
pub mod bus;

pub const PORTS: [u32; 4] = [0x4800_0000, 0x4800_0400, 0x4800_0800, 0x4800_1400];
pub const LETTER: [u8; 4] = *b"ABCF";
pub const CFGR: u32 = 0x00;
pub const PULL: u32 = 0x0C;
pub const IDT: u32 = 0x10;
pub const MUXH: u32 = 0x24;
pub const CRM: u32 = 0x4002_1000;

pub fn rd(a: u32) -> u32 {
    unsafe { read_volatile(a as *const u32) }
}
pub fn wr(a: u32, v: u32) {
    unsafe { write_volatile(a as *mut u32, v) }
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

/// Changes a two-bit field of a pin.
pub fn field(reg: u32, pin: u32, v: u32) {
    wr(reg, rd(reg) & !(3 << (2 * pin)) | v << (2 * pin));
}

/// PB1 as a plain input; gives back what it was.
pub fn pb1_input() -> (u32, u32) {
    let old = (rd(PORTS[1] + CFGR), rd(PORTS[1] + PULL));
    field(PORTS[1] + CFGR, 1, 0);
    field(PORTS[1] + PULL, 1, 0);
    old
}

pub fn pb1_back(old: (u32, u32)) {
    field(PORTS[1] + CFGR, 1, old.0 >> 2 & 3);
    field(PORTS[1] + PULL, 1, old.1 >> 2 & 3);
}

/// The RF chip's own pin 0 or 1 gives out signal `code`. Gives back the two registers.
pub fn chip_pin(n: u32, code: u16) -> (u16, u16) {
    let old = (bus::read(0x33), bus::read(0x34));
    bus::write(0x34, old.1 & !(15 << (4 * n)) | code << (4 * n));
    bus::write(0x33, old.0 & !(0x100 << n));
    old
}

pub fn chip_back(old: (u16, u16)) {
    bus::write(0x34, old.1);
    bus::write(0x33, old.0);
}

#[inline(never)]
pub fn save(api: &Api, at: u32, data: &[u8]) -> bool {
    at > 0x14C000 && (api.nor_erase_sector)(at) && (api.nor_write)(at, data.as_ptr(), data.len() as u32)
}

/// Where this app sits in the memory chip; 0 if it cannot tell.
#[inline(never)]
pub fn own_slot(api: &Api) -> u32 {
    for i in 0..9 {
        let at = 0x14C000 + i * 0x8000;
        let mut h = [0u8; 18];
        if (api.nor_read)(at, h.as_mut_ptr(), 18) && &h[..4] == b"OVL1" && &h[12..18] == b"PROBE\0" {
            return at;
        }
    }
    0
}

#[inline(never)]
pub fn row(api: &Api, y: i16, t: &[u8]) {
    let p = pal();
    (api.fill_rect)(8, y, W as u16 - 8, 10, p.bg);
    text(api, 8, y, t, p.text, p.bg, F6);
}

pub fn leave(api: &Api) {
    (api.set_holds_rx)(false);
    (api.set_af_out)(false);
    (api.set_speaker)(false);
    (api.set_backlight_hold)(false);
}

/// Clears the screen and draws the title and the line at the bottom.
#[inline(never)]
pub fn page(api: &Api, name: &[u8], help: &[u8]) {
    let p = pal();
    (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
    app_theme::title(api, name, b"");
    text(api, 8, 100, help, p.dim, p.bg, F6);
    text(api, 8, 114, b"UP/DOWN PAGE", p.dim, p.bg, F6);
}
