//! Directions for games: 256 to a full turn, without a math library.

static QUARTER: [u8; 65] = [
    0, 6, 13, 19, 25, 31, 37, 44, 50, 56, 62, 68, 74, 80, 86, 92, 98,
    103, 109, 115, 120, 126, 131, 136, 142, 147, 152, 157, 162, 167, 171, 176, 180, 185,
    189, 193, 197, 201, 205, 208, 212, 215, 219, 222, 225, 228, 231, 233, 236, 238, 240,
    242, 244, 246, 247, 249, 250, 251, 252, 253, 254, 254, 255, 255, 255,
];

/// 255 times the sine.
#[inline(never)]
pub fn sin(a: u8) -> i32 {
    let i = (a & 127) as usize;
    let v = QUARTER[if i <= 64 { i } else { 128 - i }] as i32;
    if a < 128 { v } else { -v }
}

pub fn cos(a: u8) -> i32 {
    sin(a.wrapping_add(64))
}
