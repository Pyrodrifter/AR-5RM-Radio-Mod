//! Menus of the original UV-5RM firmware by jakegarrett13-afk: the startup
//! picture shows, dimmed, behind the rows.

use super::list::{fill, ListSource, ROW_HEIGHT, TITLE_HEIGHT};
use super::theme;
use super::{backdrop, SCREEN_H, SCREEN_W};
use crate::ui::fonts::FONT_6X10;
use embedded_graphics::mono_font::{MonoFont, MonoTextStyle};
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::text::Text;

pub(super) const RIGHT_MARGIN: i32 = 4;
pub(super) const TEXT_X: i32 = 4;
pub(super) const VALUE_X: i32 = 4;
pub(super) const MENU_FONT: MonoFont = FONT_6X10;

#[inline(never)]
pub(super) fn txt<D>(lcd: &mut D, s: &str, x: i32, baseline_y: i32, color: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    Text::new(s, Point::new(x, baseline_y), MonoTextStyle::new(&MENU_FONT, color))
        .draw(lcd)
        .ok();
}

/// The colour halfway between two.
#[inline(never)]
pub(super) fn mix(a: Rgb565, b: Rgb565) -> Rgb565 {
    Rgb565::new((a.r() + b.r()) / 2, (a.g() + b.g()) / 2, (a.b() + b.b()) / 2)
}

/// The picture is too dark to read a light theme's black text on.
#[inline(never)]
fn picture<D>(lcd: &mut D, read: &mut dyn FnMut(u32, &mut [u8]), y: i32, h: i32)
where
    D: DrawTarget<Color = Rgb565>,
{
    if theme::light() {
        fill(lcd, 0, y, SCREEN_W, h, theme::t().bg);
    } else {
        backdrop::draw_image(lcd, read, y, h, true);
    }
}

#[inline(never)]
pub(super) fn title_bar<D>(lcd: &mut D, name: &str, _right: &str)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    fill(lcd, 0, 0, SCREEN_W, TITLE_HEIGHT, mix(t.card, t.card_hi));
    let x = (SCREEN_W - name.len() as i32 * 6) / 2;
    txt(lcd, name, x, FONT_6X10.baseline as i32 + 2, t.text);
}

/// Paints a row's backing. Returns the colours of its label and its value.
pub(super) fn row<D>(lcd: &mut D, source: &mut dyn ListSource, y: i32, used: bool, selected: bool) -> (Rgb565, Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    if used && selected {
        fill(lcd, 0, y, SCREEN_W, ROW_HEIGHT, t.card_hi);
    } else {
        picture(lcd, &mut |addr, buf| source.read_flash(addr, buf), y, ROW_HEIGHT);
    }
    (t.text, t.text)
}

/// Backing for a full page from `y` down.
pub(super) fn page<D>(lcd: &mut D, read: &mut dyn FnMut(u32, &mut [u8]), y: i32)
where
    D: DrawTarget<Color = Rgb565>,
{
    picture(lcd, read, y, SCREEN_H - y);
}

/// A page's title and the field being typed.
pub(super) fn page_colors() -> (Rgb565, Rgb565) {
    let t = theme::t();
    (t.text, t.warn)
}

/// The colour of a character under a cursor block of colour `_block`.
pub(super) fn text_color_on(_block: Rgb565) -> Rgb565 {
    theme::t().bg
}
