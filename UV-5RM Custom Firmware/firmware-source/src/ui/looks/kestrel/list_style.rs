//! Menus of polystirenman's Kestrel firmware (GPL-3.0): a scroll bar at the
//! right and the keys along the bottom.

use super::font::text;
use super::list::{draw_value, fill, ListSource, ROW_HEIGHT, TITLE_HEIGHT, VISIBLE_ROWS};
use super::theme;
use super::{SCREEN_H, SCREEN_W};
use crate::ui::fonts::FONT_6X10;
use embedded_graphics::mono_font::{ascii::FONT_5X8, MonoFont};
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;

pub(super) const RIGHT_MARGIN: i32 = 5;
pub(super) const TEXT_X: i32 = 4;
pub(super) const VALUE_X: i32 = 4;
pub(super) const MENU_FONT: MonoFont = FONT_6X10;
/// The bar of keys.
pub(super) const BOTTOM: i32 = 11;
const SCROLL_W: i32 = 2;

pub(super) fn txt<D>(lcd: &mut D, s: &str, x: i32, baseline_y: i32, color: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    text(lcd, s, &MENU_FONT, x, baseline_y, color, None);
}

#[inline(never)]
pub(super) fn title_bar<D>(lcd: &mut D, name: &str, right: &str)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    fill(lcd, 0, 0, SCREEN_W, TITLE_HEIGHT - 1, t.bg);
    fill(lcd, 0, TITLE_HEIGHT - 1, SCREEN_W, 1, t.accent);
    let baseline = FONT_6X10.baseline as i32 + 2;
    txt(lcd, name, TEXT_X, baseline, t.text);
    draw_value(lcd, right, baseline, t.dim);
}

/// Where a list too long for the screen is.
pub(super) fn scroll_bar<D>(lcd: &mut D, top: usize, total: usize)
where
    D: DrawTarget<Color = Rgb565>,
{
    if total <= VISIBLE_ROWS {
        return;
    }
    let t = theme::t();
    let (x, area) = (SCREEN_W - SCROLL_W, VISIBLE_ROWS as i32 * ROW_HEIGHT);
    let h = (area * VISIBLE_ROWS as i32 / total as i32).max(6);
    fill(lcd, x, TITLE_HEIGHT, SCROLL_W, area, t.line);
    fill(lcd, x, TITLE_HEIGHT + (area - h) * top as i32 / (total - VISIBLE_ROWS) as i32, SCROLL_W, h, t.text);
}

/// The bottom bar: `keys` bright and `words` dim, laid out by spaces.
#[inline(never)]
pub(super) fn hint<D>(lcd: &mut D, keys: &str, words: &str)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    fill(lcd, 0, SCREEN_H - BOTTOM, SCREEN_W, BOTTOM, t.card);
    text(lcd, keys, &FONT_5X8, 3, SCREEN_H - 3, t.text, None);
    text(lcd, words, &FONT_5X8, 3, SCREEN_H - 3, t.dim, None);
}

/// Paints a row's backing. Returns the colours of its label and its value.
pub(super) fn row<D>(lcd: &mut D, _source: &mut dyn ListSource, y: i32, used: bool, selected: bool) -> (Rgb565, Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let on = used && selected;
    fill(lcd, 0, y, SCREEN_W - SCROLL_W, ROW_HEIGHT, if on { t.accent } else { t.bg });
    if on { (t.bg, t.bg) } else { (t.text, t.dim) }
}

/// The colour of a character under a cursor block of colour `block`.
pub(super) fn text_color_on(block: Rgb565) -> Rgb565 {
    let t = theme::t();
    if block == t.bg { t.accent } else { t.bg }
}
