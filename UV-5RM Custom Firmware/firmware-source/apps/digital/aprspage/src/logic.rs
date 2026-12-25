//! APRS: your message as a status, or the middle of your grid square as a position. APRS
//! packets are repeated and put on public maps with your call sign. In the US they belong
//! on 144.390 MHz.

use bf5rh_abi::{Api, AppEvent, AppResult};

#[path = "../../../aprs.rs"]
mod aprs;
#[path = "../../flow.rs"]
mod flow;
#[path = "../../../keep.rs"]
mod keep;
#[path = "../../../station.rs"]
pub mod station;
#[path = "../../../tones.rs"]
pub mod tones;
use aprs::Frame;
use flow::Item;
use station::Station;
use tones::{word, Air};

pub const PLACE: u8 = 2;
pub const TITLE: &[u8] = b"APRS";
pub static ITEMS: [Item; 2] = [
    Item { name: b"STATUS", about: b"YOUR MESSAGE", slot: 0, free: 0 },
    Item { name: b"GRID POSITION", about: b"PUBLIC, ON MAPS", slot: 0, free: 0 },
];
const STATUS: usize = 0;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    flow::run(api, ev)
}

pub fn shown(st: &Station, item: usize, out: &mut [u8]) -> usize {
    let mut n = 0;
    let place: [&[u8]; 2] = if item == STATUS { [b"", b""] } else { [st.grid(), b" "] };
    for part in [st.call(), b"-7: ", place[0], place[1], st.message()] {
        out[n..n + part.len()].copy_from_slice(part);
        n += part.len();
    }
    n
}

pub fn ready(st: &Station, item: usize) -> Result<(), &'static [u8]> {
    if !aprs::fits(st.call()) {
        Err(b"TYPE YOUR CALL FIRST")
    } else if item == STATUS && st.message().is_empty() {
        Err(b"TYPE A MESSAGE FIRST")
    } else if item != STATUS && middle(st.grid()).is_none() {
        Err(b"TYPE YOUR GRID FIRST")
    } else {
        Ok(())
    }
}

/// The middle of a grid square of four or six places, in ten-thousandths of a minute.
fn middle(grid: &[u8]) -> Option<(i32, i32)> {
    let at = |i: usize, low: u8, n: u8| grid.get(i).and_then(|c| c.checked_sub(low)).filter(|v| *v < n).map(i32::from);
    let mut lon = at(0, b'A', 18)? * 1200 + at(2, b'0', 10)? * 120 - 10_800;
    let mut lat = at(1, b'A', 18)? * 600 + at(3, b'0', 10)? * 60 - 5_400;
    if grid.len() < 5 {
        lon += 60;
        lat += 30;
        return Some((lat * 10_000, lon * 10_000));
    }
    lon += at(4, b'A', 24)? * 5;
    lat *= 10_000;
    lat += at(5, b'A', 24)? * 25_000 + 12_500;
    Some((lat, lon * 10_000 + 25_000))
}

pub fn send(api: &Api, st: &Station, item: usize) -> Option<bool> {
    let mut f = Frame::begin(st.call());
    if item == STATUS {
        f.put(b">");
        f.put(st.message());
    } else {
        let (lat, lon) = middle(st.grid())?;
        f.position(lat, lon);
        f.put(st.message());
    }
    let mut air = Air::open(api, word(12_000))?;
    let going = aprs::send(&mut air, &mut f, |i, n| flow::progress(api, i, n));
    Some(air.finish(going))
}
