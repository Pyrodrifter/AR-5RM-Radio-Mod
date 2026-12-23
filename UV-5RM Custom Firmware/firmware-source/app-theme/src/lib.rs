//! The home screen's colour themes for apps, so they follow the radio's
//! theme and the DAY/NIGHT key. Call `load` at the top of `app_entry`, then
//! read colours with `pal()`.
//!
//! The firmware hands out its current theme's colours as `settings_get(16..)`,
//! so an app keeps working with whichever themes the CPS puts on the radio.
//! Older firmware answers 0 there; apps are then Night Ops. This lives outside
//! `bf5rh-abi` so the ABI hash, and with it every installed app, stays valid.
#![no_std]

use bf5rh_abi::{Api, AppResult};

/// RGB565 colours, named and ordered as in the firmware's `ui::theme`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Palette {
    /// Screen background.
    pub bg: u16,
    /// Title bars and panels, a step off the background.
    pub card: u16,
    /// Rules, grids, tracks and the selected row.
    pub card_hi: u16,
    /// Rules that must stand out from `card_hi`.
    pub line: u16,
    pub text: u16,
    pub dim: u16,
    /// Labels, headings and graph traces.
    pub accent: u16,
    pub ok: u16,
    pub warn: u16,
    pub alert: u16,
}

const COLORS: usize = 10;
const _: () = assert!(core::mem::size_of::<Palette>() == COLORS * 2);

const fn c(r: u16, g: u16, b: u16) -> u16 {
    ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
}

static NIGHT_OPS: Palette = Palette {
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
};

static mut CURRENT: Palette =
    Palette { bg: 0, card: 0, card_hi: 0, line: 0, text: 0, dim: 0, accent: 0, ok: 0, warn: 0, alert: 0 };

/// Reads the radio's theme. Cheap enough to call on every event.
#[inline(never)]
pub fn load(api: &Api) {
    unsafe {
        let current = core::ptr::addr_of_mut!(CURRENT);
        for i in 0..COLORS {
            *(current as *mut u16).add(i) = (api.settings_get)(16 + i as u16) as u16;
        }
        if (*current).text == (*current).bg {
            *current = NIGHT_OPS;
        }
    }
}

/// The bar at the top of the radio's own screens: the app's name after a tick
/// in the theme's colour, `right` at the other end, over a rule. It fills the
/// first 14 rows.
#[inline(never)]
pub fn title(api: &Api, name: &[u8], right: &[u8]) {
    let p = pal();
    (api.fill_rect)(0, 0, 160, 13, p.bg);
    (api.fill_rect)(2, 1, 3, 11, p.accent);
    (api.fill_rect)(2, 13, 156, 1, p.line);
    let right_x = 151 - right.len() as i16 * 7;
    for (s, mut x, color) in [(name, 11, p.text), (right, right_x, p.dim)] {
        for c in s {
            (api.draw_text)(x, 2, c, 1, color, p.bg, 1);
            x += 7;
        }
    }
}

/// Clears a row or a readout, for text from x = 8 on: a card with corner
/// brackets when `on`, as the radio's lists show the selected row, else the
/// background. Returns its colour, for the text on it.
#[inline(never)]
pub fn row(api: &Api, y: i16, h: u16, on: bool) -> u16 {
    let p = pal();
    (api.fill_rect)(2, y, 156, h, if on { p.card } else { p.bg });
    if !on {
        return p.bg;
    }
    for x in [2, 156] {
        for (dx, w, dy, tall) in [(0, 2, 0, 4), (0, 2, h as i16 - 4, 4), (-2, 4, 0, 2), (-2, 4, h as i16 - 2, 2)] {
            (api.fill_rect)(if x == 2 { x } else { x + dx }, y + dy, w, tall, p.accent);
        }
    }
    p.card
}

/// The app's place in its folder, set by `source-changes/pack_folders.py`.
const FOLDER_ITEM: Option<u8> = match option_env!("FOLDER_ITEM") {
    Some(s) => Some(s.as_bytes()[0] - b'0'),
    None => None,
};

/// Wrap `app_entry`'s result in this. In a folder, EXIT goes back to the folder's list.
/// The firmware only puts the receiver right when an app leaves the package, so the app
/// first does what it does for a `Leave` event. On its own, an app isn't changed by this.
#[inline(always)]
pub fn in_folder(api: &Api, result: AppResult, leave: impl FnOnce()) -> AppResult {
    match (FOLDER_ITEM, result) {
        (Some(item), AppResult::Exit) => {
            leave();
            (api.handoff_write)(&item, 1);
            AppResult::Chain(0)
        }
        (_, result) => result,
    }
}

/// Kept out of line: apps use colours in many places and have little room.
#[inline(never)]
pub fn pal() -> &'static Palette {
    unsafe { &*core::ptr::addr_of!(CURRENT) }
}
