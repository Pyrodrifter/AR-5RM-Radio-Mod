//! Menus of the Clean UI (November 2026).

use super::list::{draw_value, fill, ListSource, ROW_HEIGHT, TITLE_HEIGHT};
use super::theme;
use super::{SCREEN_H, SCREEN_W};
use crate::ui::fonts::FONT_6X10;
use embedded_graphics::mono_font::{MonoFont, MonoTextStyle};
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::text::Text;

const PANEL_X: i32 = 2;
const PANEL_W: i32 = SCREEN_W - 2 * PANEL_X;
pub(super) const RIGHT_MARGIN: i32 = 4;
pub(super) const TEXT_X: i32 = 11;
pub(super) const VALUE_X: i32 = 6;
pub(super) const MENU_FONT: MonoFont = MonoFont { character_spacing: 1, ..FONT_6X10 };

/// The pixel 6x10 with a pixel of letter spacing: crisp at this size.
#[inline(never)]
pub(super) fn txt<D>(lcd: &mut D, s: &str, x: i32, baseline_y: i32, color: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    Text::new(s, Point::new(x, baseline_y), MonoTextStyle::new(&MENU_FONT, color))
        .draw(lcd)
        .ok();
}

#[inline(never)]
pub(super) fn title_bar<D>(lcd: &mut D, name: &str, right: &str)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    fill(lcd, PANEL_X, 0, PANEL_W, TITLE_HEIGHT - 1, t.card);
    fill(lcd, PANEL_X, TITLE_HEIGHT - 1, PANEL_W, 1, t.card_hi);
    let baseline = FONT_6X10.baseline as i32 + 2;
    txt(lcd, name, 6, baseline, t.accent);
    draw_value(lcd, right, baseline, t.dim);
}

/// Paints a row's backing. Returns the colours of its label and its value.
pub(super) fn row<D>(lcd: &mut D, _source: &mut dyn ListSource, y: i32, used: bool, selected: bool) -> (Rgb565, Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let back = if !used {
        t.bg
    } else if selected {
        t.card_hi
    } else {
        t.card
    };
    fill(lcd, PANEL_X, y + 1, PANEL_W, ROW_HEIGHT - 1, back);
    if selected {
        fill(lcd, PANEL_X, y + 1, 2, ROW_HEIGHT - 1, t.accent);
        (t.text, t.text)
    } else {
        (t.text, t.accent)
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
    (t.accent, t.accent)
}

/// The colour of a character under a cursor block of colour `_block`.
pub(super) fn text_color_on(_block: Rgb565) -> Rgb565 {
    theme::t().bg
}
