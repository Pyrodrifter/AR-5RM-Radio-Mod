//! APRS packets: AX.25 frames as 1200 and 2200 Hz tones at 1200 baud.

use super::tones::{word, Air};

const FLAG: u8 = 0x7E;
/// 300 ms of flags for the receiver to open and lock on.
const FLAGS: usize = 45;
/// Enough for a position with speed, height and the longest message.
pub const MOST: usize = 108;

pub struct Frame {
    pub b: [u8; MOST],
    pub n: usize,
}

impl Frame {
    pub fn put(&mut self, s: &[u8]) {
        for &c in s {
            if self.n < MOST {
                self.b[self.n] = c;
                self.n += 1;
            }
        }
    }

    /// A number with this many digits.
    pub fn digits(&mut self, v: u32, count: u32) {
        for i in (0..count).rev() {
            self.put(&[b'0' + (v / 10u32.pow(i) % 10) as u8]);
        }
    }

    fn address(&mut self, call: &[u8], ssid: u8, last: bool) {
        for i in 0..6 {
            self.put(&[call.get(i).copied().unwrap_or(b' ') << 1]);
        }
        self.put(&[0x60 | ssid << 1 | u8::from(last)]);
    }

    /// From your call sign as station 7, a handheld, by way of the usual two repeats.
    /// APZ is the name APRS keeps for experiments.
    pub fn begin(call: &[u8]) -> Frame {
        let mut f = Frame { b: [0; MOST], n: 0 };
        f.address(b"APZBAO", 0, false);
        f.address(call, 7, false);
        f.address(b"WIDE1", 1, false);
        f.address(b"WIDE2", 1, true);
        f.put(&[0x03, 0xF0]);
        f
    }

    /// Latitude and longitude in ten-thousandths of a minute, with a person as the symbol.
    pub fn position(&mut self, lat: i32, lon: i32) {
        self.put(b"!");
        for (v, wide, signs, after) in [(lat, 2, b"NS", b'/'), (lon, 3, b"EW", b'[')] {
            let (deg, min) = (v.unsigned_abs() / 600_000, v.unsigned_abs() % 600_000 / 100);
            self.digits(deg, wide);
            self.digits(min / 100, 2);
            self.put(b".");
            self.digits(min % 100, 2);
            self.put(&[signs[usize::from(v < 0)], after]);
        }
    }
}

/// A call sign that fits an address: six letters and digits at most.
pub fn fits(call: &[u8]) -> bool {
    (3..=6).contains(&call.len()) && call.iter().all(u8::is_ascii_alphanumeric)
}

fn crc(bytes: &[u8]) -> u16 {
    let mut crc = 0xFFFFu16;
    for &b in bytes {
        crc ^= b as u16;
        for _ in 0..8 {
            crc = crc >> 1 ^ if crc & 1 != 0 { 0x8408 } else { 0 };
        }
    }
    !crc
}

/// Zeros change the tone, ones keep it, and five ones in a row are followed by a zero.
#[inline(never)]
pub fn send(air: &mut Air, f: &mut Frame, mut progress: impl FnMut(usize, usize)) -> bool {
    let sum = crc(&f.b[..f.n]).to_le_bytes();
    let bit_time = air.rate * 25 / 3; // 833 us
    let (mut high, mut ones) = (false, 0);
    let mut bit = |one: bool| {
        high ^= !one;
        air.counts(if high { word(22_000) } else { word(12_000) }, bit_time)
    };
    let all = FLAGS + f.n + 5;
    for i in 0..all {
        let (byte, stuff) = match i.checked_sub(FLAGS) {
            Some(k) if k < f.n => (f.b[k], true),
            Some(k) if k < f.n + 2 => (sum[k - f.n], true),
            _ => (FLAG, false),
        };
        for k in 0..8 {
            let one = byte >> k & 1 != 0;
            if !bit(one) {
                return false;
            }
            ones = if one && stuff { ones + 1 } else { 0 };
            if ones == 5 {
                ones = 0;
                if !bit(false) {
                    return false;
                }
            }
        }
        progress(i, all);
    }
    true
}
