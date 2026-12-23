//! Text over several lines, broken between words.

use bf5rh_abi::Api;
use game_kit::*;

/// Returns where the next line would go.
#[inline(never)]
pub fn wrapped(api: &Api, x: i16, mut y: i16, cols: usize, mut words: &[u8], color: u16, bg: u16) -> i16 {
    while !words.is_empty() {
        let mut end = words.len();
        if end > cols {
            end = cols;
            while end > 0 && words[end] != b' ' {
                end -= 1;
            }
            if end == 0 {
                end = cols;
            }
        }
        text(api, x, y, &words[..end], color, bg, F6);
        y += 11;
        words = &words[end..];
        if let [b' ', rest @ ..] = words {
            words = rest;
        }
    }
    y
}
