//! What SIGNAL, DIGITAL and SERIAL keep: one flash sector no other part of the radio
//! uses. The signal profile comes first, where the firmware reads it at start-up.

use bf5rh_abi::Api;

const SECTOR: u32 = 0x1E_F000;
const USED: usize = 192;
/// The profile, 64 bytes, in the layout of `SIGNAL_PROFILE_ADDR` in the firmware.
#[allow(dead_code)]
pub const PROFILE: usize = 0;
/// `Station`, 64 bytes.
#[allow(dead_code)]
pub const STATION: usize = 64;
/// SIGNAL's own choices, 32 bytes.
#[allow(dead_code)]
pub const CHOICES: usize = 128;

static mut ALL: [u8; USED] = [0; USED];

fn all(api: &Api) -> &'static mut [u8; USED] {
    let b = unsafe { &mut *core::ptr::addr_of_mut!(ALL) };
    (api.nor_read)(SECTOR, b.as_mut_ptr(), USED as u32);
    b
}

fn sum(b: &[u8]) -> u8 {
    b.iter().fold(0, |s, x| s ^ x)
}

/// A record starts with its mark. Byte 3 makes all of its bytes XOR to zero.
#[inline(never)]
pub fn load(api: &Api, at: usize, mark: u8, out: &mut [u8]) -> bool {
    let from = &all(api)[at..at + out.len()];
    let good = from[0] == mark && sum(from) == 0;
    if good {
        out.copy_from_slice(from);
    }
    good
}

/// Writes one record and keeps the others. False if it doesn't read back.
#[inline(never)]
pub fn save(api: &Api, at: usize, record: &mut [u8]) -> bool {
    record[3] = 0;
    record[3] = sum(record);
    let b = all(api);
    let place = at..at + record.len();
    if b[place.clone()] == *record {
        return true;
    }
    b[place.clone()].copy_from_slice(record);
    (api.nor_erase_sector)(SECTOR);
    (api.nor_write)(SECTOR, b.as_ptr(), USED as u32);
    all(api)[place] == *record
}
