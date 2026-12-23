//! The text drawing of polystirenman's Kestrel firmware (GPL-3.0), on the
//! fonts the apps use, plus its frequency digits.

use super::theme;
use crate::ui::fonts::FONT_9X18;
use embedded_graphics::geometry::Size;
use embedded_graphics::image::ImageRaw;
use embedded_graphics::mono_font::{mapping::StrGlyphMapping, MonoFont, MonoTextStyle};
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::text::Text;

/// Digits taller and bolder than the 9x18 font's: '-' to '9' of X11's 10x20
/// (public domain) without the blank rows and column.
pub(super) const FONT_FREQ: MonoFont = MonoFont {
    image: ImageRaw::new(include_bytes!("font_freq.raw"), 16),
    glyph_mapping: &StrGlyphMapping::new("\0-9", 0),
    character_size: Size::new(9, 15),
    baseline: 13,
    ..FONT_9X18
};

pub(super) fn width(s: &str, font: &MonoFont) -> i32 {
    s.len() as i32 * font.character_size.width as i32
}

/// Draws `s` from `x` over what is there, or in filled cells if given a
/// background. Returns the x after it.
#[inline(never)]
pub(super) fn text<D>(lcd: &mut D, s: &str, font: &MonoFont, x: i32, baseline: i32, color: Rgb565, bg: Option<Rgb565>) -> i32
where
    D: DrawTarget<Color = Rgb565>,
{
    let mut style = MonoTextStyle::new(font, color);
    style.background_color = bg;
    Text::new(s, Point::new(x, baseline), style).draw(lcd).ok();
    x + width(s, font)
}

/// The side you're not on: between `text` and `dim`.
#[inline(never)]
pub(super) fn quiet() -> Rgb565 {
    let t = theme::t();
    Rgb565::new((t.text.r() + t.dim.r()) / 2, (t.text.g() + t.dim.g()) / 2, (t.text.b() + t.dim.b()) / 2)
}
