//! Boxes that may be partly off the screen, for things that move across it.

use bf5rh_abi::Api;
use game_kit::{H, W};

/// Only what's between `top` and the bottom of the screen is drawn.
#[inline(never)]
pub fn fill(api: &Api, top: i16, x: i16, y: i16, w: i16, h: i16, color: u16) {
    let (x0, y0) = (x.max(0), y.max(top));
    let (x1, y1) = ((x + w).min(W), (y + h).min(H));
    if x1 > x0 && y1 > y0 {
        (api.fill_rect)(x0, y0, (x1 - x0) as u16, (y1 - y0) as u16, color);
    }
}

/// A picture of up to 16 dots across, the first in the highest bit. Dots of a row that touch are one box.
#[allow(dead_code)]
#[inline(never)]
pub fn sprite(api: &Api, top: i16, x: i16, y: i16, rows: &[u16], color: u16) {
    for (dy, &row) in rows.iter().enumerate() {
        let (mut bits, mut at) = (row, x);
        while bits != 0 {
            let gap = bits.leading_zeros() as i16;
            bits <<= gap;
            let run = (!bits).leading_zeros().min(16) as i16;
            fill(api, top, at + gap, y + dy as i16, run, 1, color);
            bits = if run == 16 { 0 } else { bits << run };
            at += gap + run;
        }
    }
}
