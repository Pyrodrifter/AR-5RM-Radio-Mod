//! What the menu asks the loader for, passed in the handoff buffer.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Request {
    /// Where the packed game starts in flash.
    pub from: u32,
    /// The end of the stored bytes that packed games may copy from.
    pub shared_end: u32,
    pub len: u16,
    /// The handoff if it can't start: the game's place in the list, and a 1.
    pub back: u16,
    /// Of everything the loader fills: the game and the zeros up to the loader itself.
    pub sum: u32,
}

pub const SIZE: u16 = core::mem::size_of::<Request>() as u16;

/// FNV-1a, which takes less code than a CRC.
pub const SUM_START: u32 = 0x811C_9DC5;
pub const fn add(sum: u32, byte: u32) -> u32 {
    (sum ^ byte).wrapping_mul(0x0100_0193)
}
