//! The programming cable's serial port, for apps. The firmware hands over the bytes that
//! come in (`settings_get(10)`) and stops looking for the CPS until the app closes.

use bf5rh_abi::Api;

/// Can this firmware do that?
pub fn ready(api: &Api) -> bool {
    (api.settings_get)(11) == 1
}

pub fn byte(api: &Api) -> Option<u8> {
    let b = (api.settings_get)(10);
    (b & 0x100 != 0).then_some(b as u8)
}

#[cfg(target_os = "none")]
#[allow(dead_code)]
mod hw {
    const STS: *const u32 = 0x4001_3800 as *const u32;
    const DT: *mut u32 = 0x4001_3804 as *mut u32;
    const BAUD: *mut u32 = 0x4001_3808 as *mut u32;

    pub fn send(bytes: &[u8]) {
        for &b in bytes {
            unsafe {
                while STS.read_volatile() & 1 << 7 == 0 {}
                DT.write_volatile(b as u32);
            }
        }
    }
    /// The clock divider: twice as much is half the speed.
    pub fn divider() -> u32 {
        unsafe { BAUD.read_volatile() }
    }
    pub fn set_divider(d: u32) {
        unsafe {
            while STS.read_volatile() & 1 << 6 == 0 {}
            BAUD.write_volatile(d);
        }
    }
}
#[cfg(not(target_os = "none"))]
#[allow(dead_code)]
mod hw {
    pub fn send(_: &[u8]) {}
    pub fn divider() -> u32 {
        938
    }
    pub fn set_divider(_: u32) {}
}
#[allow(unused_imports)]
pub use hw::*;
