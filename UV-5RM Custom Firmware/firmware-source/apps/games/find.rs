//! Finds a packed program for the loader. Used by the menus of GAMES and of app folders.

use super::request::Request;
use bf5rh_abi::Api;

/// The slot that holds the package called `name`, which is padded as in a header.
#[inline(never)]
fn slot_of(api: &Api, name: &[u8; 16]) -> Option<u32> {
    (0..9).map(|slot| 0x14_C000 + slot * 0x8000).find(|&base| {
        let mut h = [0u8; 28];
        (api.nor_read)(base, h.as_mut_ptr(), 28) && h[..4] == *b"OVL1" && h[12..] == *name
    })
}

#[inline(never)]
fn read_u32(api: &Api, addr: u32) -> u32 {
    let mut b = [0u8; 4];
    (api.nor_read)(addr, b.as_mut_ptr(), 4);
    u32::from_le_bytes(b)
}

/// The last segment of `package` starts with two words for each program. The first has
/// its length, and where it starts in its slot (the top bit means the slot of `more`);
/// the second is its checksum. Everything before that segment is shared.
pub fn item(api: &Api, package: &[u8; 16], more: &[u8; 16], index: u8) -> Option<Request> {
    let base = slot_of(api, package)?;
    let table = base + read_u32(api, base + 28 + 3 * 20);
    let at = table + index as u32 * 8;
    let place = read_u32(api, at);
    let slot = if place >> 31 != 0 { slot_of(api, more)? } else { base };
    Some(Request {
        from: slot + (place >> 16 & 0x7FFF),
        shared_end: table,
        len: place as u16,
        back: 0x100 | index as u16,
        sum: read_u32(api, at + 4),
    })
}
