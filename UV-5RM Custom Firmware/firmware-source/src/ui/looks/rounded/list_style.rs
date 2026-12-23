//! Menus of the Rounded UI (November 2026).

use super::list::{draw_value, fill, ListSource, ROW_HEIGHT, TITLE_HEIGHT};
use super::theme;
use super::{SCREEN_H, SCREEN_W};
use crate::ui::fonts::FONT_6X10;
use embedded_graphics::image::GetPixel;
use embedded_graphics::mono_font::MonoFont;
use embedded_graphics::pixelcolor::{BinaryColor, Rgb565};
use embedded_graphics::prelude::*;

pub(super) const RIGHT_MARGIN: i32 = 4;
pub(super) const TEXT_X: i32 = 6;
pub(super) const VALUE_X: i32 = 6;
pub(super) const MENU_FONT: MonoFont = MonoFont { character_spacing: 1, ..FONT_6X10 };

/// Add weight while keeping a clear gap between glyphs.
#[inline(never)]
pub(super) fn txt<D>(lcd: &mut D, s: &str, x: i32, baseline_y: i32, color: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    let font = &MENU_FONT;
    for (k, c) in s.bytes().enumerate() {
        let x = x + k as i32 * 7;
        let corner = Point::new((c as i32 - 32) % 16 * 6, (c as i32 - 32) / 16 * 10);
        for at in 0..60 {
            let (px, py) = (at % 6, at / 6);
            if font.image.pixel(corner + Point::new(px, py)) == Some(BinaryColor::On) {
                // Two pixels for each. An M or a W would fill up: only their middle gets two.
                let thin = c == b'M' || c == b'W';
                let w = if thin && px != 2 { 1 } else { 2 };
                fill(lcd, x + px + (thin && px > 2) as i32, baseline_y - 7 + py, w, 1, color);
            }
        }
    }
}

#[inline(never)]
pub(super) fn title_bar<D>(lcd: &mut D, name: &str, right: &str)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    fill(lcd, 0, 0, SCREEN_W, TITLE_HEIGHT - 1, t.card);
    fill(lcd, 0, TITLE_HEIGHT - 1, SCREEN_W, 1, t.accent);
    let baseline = FONT_6X10.baseline as i32 + 2;
    txt(lcd, name, 5, baseline, t.text);
    draw_value(lcd, right, baseline, t.dim);
}

/// Paints a row's backing. Returns the colours of its label and its value.
pub(super) fn row<D>(lcd: &mut D, _source: &mut dyn ListSource, y: i32, used: bool, selected: bool) -> (Rgb565, Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    fill(lcd, 0, y, SCREEN_W, ROW_HEIGHT, t.bg);
    if used && selected {
        // A bar with clipped corners.
        fill(lcd, 3, y + 1, SCREEN_W - 6, ROW_HEIGHT - 2, t.accent);
        fill(lcd, 2, y + 2, SCREEN_W - 4, ROW_HEIGHT - 4, t.accent);
        (t.bg, t.bg)
    } else {
        (t.text, t.text)
    }
}

/// Backing for a full page from `y` down.
pub(super) fn page<D>(lcd: &mut D, _read: &mut dyn FnMut(u32, &mut [u8]), y: i32)
where
    D: DrawTarget<Color = Rgb565>,
{
    fill(lcd, 0, y, SCREEN_W, SCREEN_H - y, theme::t().bg);
}

/// A page's title and the field being typed.
pub(super) fn page_colors() -> (Rgb565, Rgb565) {
    let t = theme::t();
    (t.text, t.warn)
}

/// The colour of a character under a cursor block of colour `block`.
pub(super) fn text_color_on(block: Rgb565) -> Rgb565 {
    let t = theme::t();
    if block == t.bg { t.accent } else { t.bg }
}
