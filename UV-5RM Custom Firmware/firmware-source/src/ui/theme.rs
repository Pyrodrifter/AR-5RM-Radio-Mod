//! Colour themes, picked by `Settings::theme` (bits 2..3 of settings byte 30).
//! The radio holds four, which the CPS picks from its library and stores at
//! `THEMES_ADDR`; until it does, the four built in here are used. They are from
//! Pyrodrifter's RadioFoundry fork, with its colours. Each has one signature
//! colour, `accent`, for the active card's brackets, labels, the frequency and
//! the selected value; green, amber and red mean the same in every dark one.
//! The fourth is the daylight one that the DAY/NIGHT key switches to. Apps get
//! the colours through `settings_get` (see `app-theme`).

use embedded_graphics::pixelcolor::Rgb565;

/// Four records of `RECORD` bytes, then `MAGIC`: a theme's colours in
/// `Theme`'s order as little-endian RGB565, then its name, zero-padded to 12.
/// A physical address, in a sector of the protected user area nothing else uses.
pub const THEMES_ADDR: u32 = 0x1A_F000;
pub const SET_BYTES: usize = 4 * RECORD as usize + MAGIC.len();
const RECORD: u32 = 32;
/// Last in the set, so one that was cut short doesn't count.
const MAGIC: [u8; 4] = *b"THM1";

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Theme {
    /// Screen background.
    pub bg: Rgb565,
    /// Status bar and panels, a step off the background.
    pub card: Rgb565,
    /// Unlit meter segments and the like.
    pub card_hi: Rgb565,
    /// Rules, and the brackets of cards that aren't active.
    pub line: Rgb565,
    pub text: Rgb565,
    pub dim: Rgb565,
    /// The signature colour: labels, the frequency, the active card's brackets
    /// and the selected value.
    pub accent: Rgb565,
    pub ok: Rgb565,
    pub warn: Rgb565,
    pub alert: Rgb565,
}

const fn c(r: u8, g: u8, b: u8) -> Rgb565 {
    Rgb565::new(r >> 3, g >> 2, b >> 3)
}

static THEMES: [Theme; 4] = [
    // 0: night ops: amber on near-black
    Theme {
        bg: c(14, 15, 16),
        card: c(26, 28, 30),
        card_hi: c(40, 42, 44),
        line: c(64, 68, 72),
        text: c(236, 236, 228),
        dim: c(130, 134, 136),
        accent: c(255, 176, 32),
        ok: c(92, 200, 96),
        warn: c(240, 180, 48),
        alert: c(232, 72, 56),
    },
    // 1: recon: night-vision green on dark green
    Theme {
        bg: c(10, 14, 10),
        card: c(20, 26, 20),
        card_hi: c(30, 38, 30),
        line: c(56, 72, 56),
        text: c(226, 236, 224),
        dim: c(124, 142, 122),
        accent: c(120, 230, 110),
        ok: c(92, 200, 96),
        warn: c(240, 180, 48),
        alert: c(232, 72, 56),
    },
    // 2: naval: signal orange on dark blue
    Theme {
        bg: c(12, 20, 30),
        card: c(22, 34, 48),
        card_hi: c(30, 44, 60),
        line: c(60, 84, 108),
        text: c(232, 240, 246),
        dim: c(124, 148, 168),
        accent: c(255, 112, 40),
        ok: c(92, 200, 96),
        warn: c(240, 180, 48),
        alert: c(232, 72, 56),
    },
    // 3: light: petrol on white, for sunlight
    Theme {
        bg: c(255, 255, 255),
        card: c(232, 234, 236),
        card_hi: c(208, 212, 216),
        line: c(168, 172, 176),
        text: c(0, 0, 0),
        dim: c(84, 88, 92),
        accent: c(0, 100, 130),
        ok: c(0, 136, 40),
        warn: c(176, 96, 0),
        alert: c(200, 0, 0),
    },
];

pub const COUNT: u8 = THEMES.len() as u8;

const COLORS: usize = 10;
const _: () = assert!(core::mem::size_of::<Theme>() == COLORS * 2);

static mut CURRENT: Theme = {
    let k = Rgb565::new(0, 0, 0);
    Theme { bg: k, card: k, card_hi: k, line: k, text: k, dim: k, accent: k, ok: k, warn: k, alert: k }
};
/// The loaded theme's number plus one; 0 before the first `load`.
static mut LOADED: u8 = 0;

/// Selects a theme, reading it from flash if the CPS has stored any.
/// Returns whether it changed, so callers can repaint.
pub fn load(index: u8, read: &mut dyn FnMut(u32, &mut [u8])) -> bool {
    let index = index % COUNT;
    unsafe {
        if LOADED == index + 1 {
            return false;
        }
        LOADED = index + 1;
        let current = core::ptr::addr_of_mut!(CURRENT);
        let mut magic = [0u8; 4];
        read(THEMES_ADDR + SET_BYTES as u32 - 4, &mut magic);
        if magic == MAGIC {
            read(
                THEMES_ADDR + index as u32 * RECORD,
                &mut *(current as *mut [u8; COLORS * 2]),
            );
        } else {
            *current = THEMES[index as usize];
        }
    }
    true
}

/// Which theme `t` is, to notice a change.
pub fn loaded() -> u8 {
    unsafe { LOADED }
}

#[inline(always)]
pub fn t() -> &'static Theme {
    unsafe { &*core::ptr::addr_of!(CURRENT) }
}

/// Colour `i` of the current theme in `Theme`'s order, as RGB565; 0 past the end.
pub fn color(i: u16) -> u16 {
    let colors = unsafe { &*(core::ptr::addr_of!(CURRENT) as *const [u16; COLORS]) };
    colors.get(i as usize).copied().unwrap_or(0)
}

/// Whether the theme has a light background.
pub fn light() -> bool {
    color(0) >> 15 != 0
}
