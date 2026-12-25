//! FT8 and WSPR, for WSJT-X on a PC or a phone app that listens to an FM radio. They go
//! out as audio tones over FM, so this is for contacts on a VHF or UHF simplex channel,
//! not for the shortwave bands' single-sideband segments.

use bf5rh_abi::{Api, AppEvent, AppResult};

#[path = "../../flow.rs"]
mod flow;
#[path = "../../../keep.rs"]
mod keep;
#[path = "../../../station.rs"]
pub mod station;
#[path = "../../../tones.rs"]
pub mod tones;
use flow::Item;
use station::Station;
use tones::{word, Air};

pub const PLACE: u8 = 0;
pub const TITLE: &[u8] = b"FT8 AND WSPR";
pub static ITEMS: [Item; 3] = [
    Item { name: b"FT8 CQ", about: b"CALLS CQ, 13 S", slot: 15, free: 1 },
    Item { name: b"FT8 TEXT", about: b"13 LETTERS, 13 S", slot: 15, free: 1 },
    Item { name: b"WSPR", about: b"BEACON, 111 S", slot: 120, free: 4 },
];
const FT8_CQ: usize = 0;
const FT8_TEXT: usize = 1;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    flow::run(api, ev)
}

pub fn shown(st: &Station, item: usize, out: &mut [u8]) -> usize {
    let mut n = 0;
    let mut add = |s: &[u8]| {
        out[n..n + s.len()].copy_from_slice(s);
        n += s.len();
    };
    match item {
        FT8_TEXT => {
            // FT8 has no , ! and : so those are sent as spaces.
            for &c in st.message().iter().take(13) {
                add(&[if TEXT_SET.contains(&c) { c } else { b' ' }]);
            }
        }
        _ => {
            if item == FT8_CQ {
                add(b"CQ ");
            }
            add(st.call());
            add(b" ");
            add(&st.grid()[..st.grid().len().min(4)]);
            if item != FT8_CQ {
                add(b" 30 DBM");
            }
        }
    }
    n
}

pub fn ready(st: &Station, item: usize) -> Result<(), &'static [u8]> {
    if item == FT8_TEXT {
        return if st.message().is_empty() { Err(b"TYPE A MESSAGE FIRST") } else { Ok(()) };
    }
    if st.call().is_empty() {
        return Err(b"TYPE YOUR CALL FIRST");
    }
    if six(st.call()).is_none() {
        return Err(b"CALL DOESN'T FIT IT");
    }
    if square(st.grid()).is_none() {
        return Err(b"TYPE YOUR GRID FIRST");
    }
    Ok(())
}

// ---- packing ----

/// 0-9 as 0-9 and A-Z as 10-35.
fn code(c: u8) -> Option<u32> {
    match c {
        b'0'..=b'9' => Some((c - b'0') as u32),
        b'A'..=b'Z' => Some((c - b'A') as u32 + 10),
        _ => None,
    }
}

/// A call sign as both modes hold it: the digit in third place, then up to three letters.
fn six(call: &[u8]) -> Option<[u8; 6]> {
    let mut c = [b' '; 6];
    let shift = usize::from(!call.get(2)?.is_ascii_digit());
    if call.len() + shift > 6 {
        return None;
    }
    c[shift..shift + call.len()].copy_from_slice(call);
    let good = (c[0] == b' ' || code(c[0]).is_some())
        && code(c[1]).is_some()
        && c[2].is_ascii_digit()
        && c[3..].iter().all(|x| *x == b' ' || x.is_ascii_uppercase());
    good.then_some(c)
}

/// The first four places of a grid square.
fn square(grid: &[u8]) -> Option<[u32; 4]> {
    if grid.len() < 4 || grid[..2].iter().any(|c| !(b'A'..=b'R').contains(c)) || !grid[2..4].iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some([(grid[0] - b'A') as u32, (grid[1] - b'A') as u32, (grid[2] - b'0') as u32, (grid[3] - b'0') as u32])
}

/// Bits, most significant first.
struct Bits<const N: usize> {
    b: [u8; N],
    n: usize,
}

impl<const N: usize> Bits<N> {
    fn new() -> Self {
        Bits { b: [0; N], n: 0 }
    }
    fn put(&mut self, v: u32, count: usize) {
        for i in (0..count).rev() {
            self.b[self.n / 8] |= ((v >> i & 1) as u8) << (7 - self.n % 8);
            self.n += 1;
        }
    }
    fn get(&self, i: usize) -> u8 {
        self.b[i / 8] >> (7 - i % 8) & 1
    }
}

// ---- FT8 ----

/// What each of the 77 message bits adds to the 14 bits of checksum and the 83 of error
/// correction, 13 bytes a row. Both are sums, so a message's are those of its bits.
static CHECKS: &[u8; 77 * 13] = include_bytes!("ft8.bin");
const COSTAS: [u8; 7] = [3, 1, 4, 0, 6, 5, 2];
const GRAY: [u8; 8] = [0, 1, 3, 2, 5, 6, 4, 7];
const TEXT_SET: &[u8; 42] = b" 0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ+-./?";

fn ft8_message(st: &Station, item: usize) -> Bits<22> {
    let mut m = Bits::new();
    if item == FT8_TEXT {
        // 13 places in base 42, as one number of 71 bits.
        let mut n = [0u8; 9];
        let text = st.message();
        for i in 0..13 {
            // Shorter texts sit at the right, as in WSJT-X.
            let len = text.len().min(13);
            let c = if i + len < 13 { b' ' } else { text[i + len - 13] };
            let mut carry = TEXT_SET.iter().position(|&x| x == c).unwrap_or(0) as u32;
            for b in n.iter_mut().rev() {
                carry += *b as u32 * 42;
                *b = carry as u8;
                carry >>= 8;
            }
        }
        m.put(n[0] as u32, 7);
        for &b in &n[1..] {
            m.put(b as u32, 8);
        }
        m.put(0, 6);
    } else {
        let c = six(st.call()).unwrap_or([b' '; 6]);
        let letter = |x: u8| if x == b' ' { 0 } else { (x - b'A') as u32 + 1 };
        let first = if c[0] == b' ' { 0 } else { code(c[0]).unwrap_or(0) + 1 };
        let mut n = (first * 36 + code(c[1]).unwrap_or(0)) * 10 + (c[2] - b'0') as u32;
        for &x in &c[3..] {
            n = n * 27 + letter(x);
        }
        let g = square(st.grid()).unwrap_or([0; 4]);
        m.put(2, 28); // CQ
        m.put(0, 1);
        m.put(n + 2_063_592 + 4_194_304, 28);
        m.put(0, 2);
        m.put(((g[0] * 18 + g[1]) * 10 + g[2]) * 10 + g[3], 15);
        m.put(1, 3);
    }
    m
}

fn ft8_symbols(st: &Station, item: usize) -> [u8; 79] {
    let mut m = ft8_message(st, item);
    let mut check = [0u8; 13];
    for i in (0..77).filter(|&i| m.get(i) != 0) {
        for (c, r) in check.iter_mut().zip(&CHECKS[i * 13..]) {
            *c ^= r;
        }
    }
    for &b in &check[..12] {
        m.put(b as u32, 8);
    }
    m.put((check[12] >> 7) as u32, 1);
    let mut out = [0u8; 79];
    for start in [0, 36, 72] {
        out[start..start + 7].copy_from_slice(&COSTAS);
    }
    for i in 0..58 {
        let v = m.get(i * 3) << 2 | m.get(i * 3 + 1) << 1 | m.get(i * 3 + 2);
        out[i + if i < 29 { 7 } else { 14 }] = GRAY[v as usize];
    }
    out
}

// ---- WSPR ----

/// The 162 synchronization bits, from the first one on.
static SYNC: [u8; 21] = [
    0xC0, 0x8E, 0x25, 0xE0, 0x25, 0x02, 0xCD, 0x1A, 0x1A, 0xA9, 0x2C, 0x6A, 0x20, 0x93, 0xB3, 0x47, 0x05, 0x30, 0x1A, 0xC6, 0x00,
];

fn wspr_symbols(st: &Station) -> [u8; 162] {
    let c = six(st.call()).unwrap_or([b' '; 6]);
    let letter = |x: u8| if x == b' ' { 26 } else { (x - b'A') as u32 };
    let mut n = (code(c[0]).unwrap_or(36) * 36 + code(c[1]).unwrap_or(0)) * 10 + (c[2] - b'0') as u32;
    for &x in &c[3..] {
        n = n * 27 + letter(x);
    }
    let g = square(st.grid()).unwrap_or([0; 4]);
    let place = (179 - 10 * g[0] - g[2]) * 180 + 10 * g[1] + g[3];
    let mut m: Bits<11> = Bits::new();
    m.put(n, 28);
    m.put(place * 128 + 30 + 64, 22);
    let mut out = [0u8; 162];
    let (mut reg, mut put) = (0u32, 0u8);
    let mut store = |bit: u32| {
        // Neighbors go far apart: each to its place number with the bits reversed.
        loop {
            let at = put.reverse_bits() as usize;
            put = put.wrapping_add(1);
            if at < 162 {
                out[at] = (bit as u8) << 1 | SYNC[at / 8] >> (7 - at % 8) & 1;
                return;
            }
        }
    };
    for i in 0..81 {
        reg = reg << 1 | m.get(i) as u32;
        store((reg & 0xF2D0_5351).count_ones() & 1);
        store((reg & 0xE461_3C47).count_ones() & 1);
    }
    out
}

/// None if the radio may not transmit there, false if PTT stopped it.
pub fn send(api: &Api, st: &Station, item: usize) -> Option<bool> {
    // 6.25 Hz and 160 ms a step from 1500 Hz, or 1.4648 Hz and 683 ms around 1500 Hz.
    let mut all = [0u8; 162];
    let (symbols, low, step, us) = if item == ITEMS.len() - 1 {
        all = wspr_symbols(st);
        (&all[..], word(14_978), 15_124u32, 682_667)
    } else {
        all[..79].copy_from_slice(&ft8_symbols(st, item));
        (&all[..79], word(15_000), 64_528, 160_000)
    };
    let tone = |s: u8| low + ((s as u32 * step + 500) / 1000) as u16;
    let mut air = Air::open(api, tone(symbols[0]))?;
    let mut going = true;
    for (i, &s) in symbols.iter().enumerate() {
        going = going && air.tone(tone(s), us);
        if going {
            flow::progress(api, i, symbols.len());
        }
    }
    Some(air.finish(going))
}
