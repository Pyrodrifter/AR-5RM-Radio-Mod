//! RTTY, the old teleprinter code, and WATERFALL, which draws your message as a picture on
//! the waterfall display of whoever is looking at the sound's spectrum.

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

pub const PLACE: u8 = 1;
pub const TITLE: &[u8] = b"RTTY, PICTURES";
pub static ITEMS: [Item; 2] = [
    Item { name: b"RTTY", about: b"45 BAUD, 2125 HZ", slot: 0, free: 0 },
    Item { name: b"WATERFALL", about: b"DRAWS THE TEXT", slot: 0, free: 0 },
];
const RTTY: usize = 0;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    flow::run(api, ev)
}

pub fn shown(st: &Station, item: usize, out: &mut [u8]) -> usize {
    let mut n = 0;
    let mut add = |s: &[u8]| {
        out[n..n + s.len()].copy_from_slice(s);
        n += s.len();
    };
    if item == RTTY {
        add(b"DE ");
        add(st.call());
        add(b" ");
    }
    add(st.message());
    if item == RTTY {
        add(b" K");
    } else {
        add(b" ");
        add(st.call());
    }
    n
}

pub fn ready(st: &Station, _: usize) -> Result<(), &'static [u8]> {
    if st.call().is_empty() {
        Err(b"TYPE YOUR CALL FIRST")
    } else if st.message().is_empty() {
        Err(b"TYPE A MESSAGE FIRST")
    } else {
        Ok(())
    }
}

pub fn send(api: &Api, st: &Station, item: usize) -> Option<bool> {
    let mut buf = [0u8; 80];
    let n = shown(st, item, &mut buf);
    let text = &buf[..n];
    let mut air = Air::open(api, word(if item == RTTY { 21_250 } else { 12_000 }))?;
    let going = if item == RTTY { rtty(api, &mut air, text) } else { waterfall(api, &mut air, text) };
    Some(air.finish(going))
}

// ---- RTTY ----

/// The codes 0-31 as letters and as figures (US). 0 where there is nothing to send.
static LETTERS: &[u8; 32] = b"\0E\nA SIU\rDRJNFCKTZLWHYPQOBG\0MXV\0";
static FIGURES: &[u8; 32] = b"\x003\n- \x0787\r$4',!:(5\")2#6019?&\0./;\0";
const TO_FIGURES: u8 = 27;
const TO_LETTERS: u8 = 31;
const BIT_US: u32 = 22_000;

fn rtty(api: &Api, air: &mut Air, text: &[u8]) -> bool {
    let (mark, space) = (word(21_250), word(22_950));
    let mut send = |code: u8| {
        let mut going = air.tone(space, BIT_US);
        for i in 0..5 {
            going = going && air.tone(if code >> i & 1 != 0 { mark } else { space }, BIT_US);
        }
        going && air.tone(mark, BIT_US * 3 / 2)
    };
    let mut figures = false;
    for code in [TO_LETTERS, TO_LETTERS, 8, 2, TO_LETTERS] {
        if !send(code) {
            return false;
        }
    }
    for (i, &c) in text.iter().enumerate() {
        flow::progress(api, i, text.len());
        let find = |set: &[u8; 32]| set.iter().position(|&x| x == c && c != 0);
        let (code, shift) = match (find(LETTERS), find(FIGURES)) {
            (Some(code), Some(_)) => (code, figures),
            (Some(code), None) => (code, false),
            (None, Some(code)) => (code, true),
            _ => continue,
        };
        if shift != figures {
            figures = shift;
            if !send(if shift { TO_FIGURES } else { TO_LETTERS }) {
                return false;
            }
        }
        if !send(code as u8) {
            return false;
        }
        // A receiver goes back to letters by itself after a space.
        if c == b' ' {
            figures = false;
        }
    }
    send(8) && send(2)
}

// ---- WATERFALL ----

/// Five columns a letter, the lowest bit at the top.
static FONT: [[u8; 5]; 59] = [
    [0x00, 0x00, 0x00, 0x00, 0x00], [0x00, 0x00, 0x5F, 0x00, 0x00], [0x00, 0x07, 0x00, 0x07, 0x00], [0x14, 0x7F, 0x14, 0x7F, 0x14],
    [0x24, 0x2A, 0x7F, 0x2A, 0x12], [0x23, 0x13, 0x08, 0x64, 0x62], [0x36, 0x49, 0x55, 0x22, 0x50], [0x00, 0x05, 0x03, 0x00, 0x00],
    [0x00, 0x1C, 0x22, 0x41, 0x00], [0x00, 0x41, 0x22, 0x1C, 0x00], [0x14, 0x08, 0x3E, 0x08, 0x14], [0x08, 0x08, 0x3E, 0x08, 0x08],
    [0x00, 0x50, 0x30, 0x00, 0x00], [0x08, 0x08, 0x08, 0x08, 0x08], [0x00, 0x60, 0x60, 0x00, 0x00], [0x20, 0x10, 0x08, 0x04, 0x02],
    [0x3E, 0x51, 0x49, 0x45, 0x3E], [0x00, 0x42, 0x7F, 0x40, 0x00], [0x42, 0x61, 0x51, 0x49, 0x46], [0x21, 0x41, 0x45, 0x4B, 0x31],
    [0x18, 0x14, 0x12, 0x7F, 0x10], [0x27, 0x45, 0x45, 0x45, 0x39], [0x3C, 0x4A, 0x49, 0x49, 0x30], [0x01, 0x71, 0x09, 0x05, 0x03],
    [0x36, 0x49, 0x49, 0x49, 0x36], [0x06, 0x49, 0x49, 0x29, 0x1E], [0x00, 0x36, 0x36, 0x00, 0x00], [0x00, 0x56, 0x36, 0x00, 0x00],
    [0x08, 0x14, 0x22, 0x41, 0x00], [0x14, 0x14, 0x14, 0x14, 0x14], [0x00, 0x41, 0x22, 0x14, 0x08], [0x02, 0x01, 0x51, 0x09, 0x06],
    [0x32, 0x49, 0x79, 0x41, 0x3E], [0x7E, 0x11, 0x11, 0x11, 0x7E], [0x7F, 0x49, 0x49, 0x49, 0x36], [0x3E, 0x41, 0x41, 0x41, 0x22],
    [0x7F, 0x41, 0x41, 0x22, 0x1C], [0x7F, 0x49, 0x49, 0x49, 0x41], [0x7F, 0x09, 0x09, 0x09, 0x01], [0x3E, 0x41, 0x49, 0x49, 0x7A],
    [0x7F, 0x08, 0x08, 0x08, 0x7F], [0x00, 0x41, 0x7F, 0x41, 0x00], [0x20, 0x40, 0x41, 0x3F, 0x01], [0x7F, 0x08, 0x14, 0x22, 0x41],
    [0x7F, 0x40, 0x40, 0x40, 0x40], [0x7F, 0x02, 0x0C, 0x02, 0x7F], [0x7F, 0x04, 0x08, 0x10, 0x7F], [0x3E, 0x41, 0x41, 0x41, 0x3E],
    [0x7F, 0x09, 0x09, 0x09, 0x06], [0x3E, 0x41, 0x51, 0x21, 0x5E], [0x7F, 0x09, 0x19, 0x29, 0x46], [0x46, 0x49, 0x49, 0x49, 0x31],
    [0x01, 0x01, 0x7F, 0x01, 0x01], [0x3F, 0x40, 0x40, 0x40, 0x3F], [0x1F, 0x20, 0x40, 0x20, 0x1F], [0x3F, 0x40, 0x38, 0x40, 0x3F],
    [0x63, 0x14, 0x08, 0x14, 0x63], [0x07, 0x08, 0x70, 0x08, 0x07], [0x61, 0x51, 0x49, 0x45, 0x43],
];

/// Time runs along the text, so it reads left to right where the spectrum moves sideways.
fn waterfall(api: &Api, air: &mut Air, text: &[u8]) -> bool {
    // A column lasts 240 ms, shared by its dots, each at its own
    // pitch: 600 Hz at the bottom up to 1800 Hz at the top.
    for (i, &c) in text.iter().enumerate() {
        flow::progress(api, i, text.len());
        let shape = FONT.get((c as usize).wrapping_sub(32)).unwrap_or(&FONT[0]);
        for x in 0..6 {
            let bits = shape.get(x).copied().unwrap_or(0);
            let dots = bits.count_ones();
            if dots == 0 {
                // Silence, more or less: too low for the picture and for most radios.
                if !air.tone(0, 240_000) {
                    return false;
                }
                continue;
            }
            // Twice through the column, so that every dot is there in both halves.
            for _ in 0..2 {
                for y in (0..7).filter(|y| bits >> y & 1 != 0) {
                    if !air.tone(word(18_000 - 2_000 * y), 120_000 / dots) {
                        return false;
                    }
                }
            }
        }
    }
    true
}
