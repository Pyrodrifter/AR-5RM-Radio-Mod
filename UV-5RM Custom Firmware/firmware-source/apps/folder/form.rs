//! A few numbers to type in, one above the other. The arrows go to the next one, and # takes
//! the last digit away.

use app_theme::row;
use bf5rh_abi::Api;
use game_kit::*;

pub struct Form<const N: usize> {
    pub v: [u32; N],
    pub on: usize,
    /// The next digit starts the number again.
    new: bool,
}

impl<const N: usize> Form<N> {
    pub const fn new(v: [u32; N]) -> Self {
        Form { v, on: 0, new: true }
    }

    pub fn press(&mut self, id: u8, most: &[u32; N]) {
        let v = &mut self.v[self.on];
        match id {
            0..=9 => {
                let more = if self.new { 0 } else { *v * 10 } + id as u32;
                if more <= most[self.on] {
                    *v = more;
                }
                self.new = false;
            }
            KEY_POUND => {
                *v /= 10;
                self.new = false;
            }
            KEY_UP => (self.on, self.new) = ((self.on + N - 1) % N, true),
            KEY_DOWN => (self.on, self.new) = ((self.on + 1) % N, true),
            _ => {}
        }
    }

    pub fn show(&self, api: &Api, i: usize, y: i16, name: &[u8], value: &[u8]) {
        let p = pal();
        let bg = row(api, y, 13, i == self.on);
        text(api, 10, y + 2, name, p.dim, bg, F6);
        text_right(api, 152, y + 2, value, p.text, bg, F6);
    }
}

/// 125 as 12.5
#[allow(dead_code)]
#[inline(never)]
pub fn tenths(api: &Api, v: u32, unit: &[u8]) -> Line {
    Line::new().n(api, v / 10).s(b".").n(api, v % 10).s(unit)
}
