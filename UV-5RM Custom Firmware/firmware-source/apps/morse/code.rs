//! Morse code. A letter is a 1 and then its marks, a 0 for each dot and a 1 for each dash.

const LETTERS: [u8; 26] = [
    0b101, 0b11000, 0b11010, 0b1100, 0b10, 0b10010, 0b1110, 0b10000, 0b100, 0b10111, 0b1101, 0b10100, 0b111, 0b110,
    0b1111, 0b10110, 0b11101, 0b1010, 0b1000, 0b11, 0b1001, 0b10001, 0b1011, 0b11001, 0b11011, 0b11100,
];
const DIGITS: [u8; 10] =
    [0b111111, 0b101111, 0b100111, 0b100011, 0b100001, 0b100000, 0b110000, 0b111000, 0b111100, 0b111110];

/// The marks of a capital letter, digit or slash; 0 for anything else.
pub fn marks(c: u8) -> u8 {
    match c {
        b'A'..=b'Z' => LETTERS[(c - b'A') as usize],
        b'0'..=b'9' => DIGITS[(c - b'0') as usize],
        b'/' => 0b110010,
        _ => 0,
    }
}
