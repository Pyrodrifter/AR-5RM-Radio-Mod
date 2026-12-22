//! Fits the apps' 160x128 screen onto the UV-21R's upright 128x160 one, so
//! the same .app layouts work on both. Apps only use filled rectangles, text,
//! blits and the native list; the first three go through here. x is scaled by
//! 4/5 and y by 5/4, and each text cell gets a font that fits its new width.
//! The emulator compiles this file too.

use embedded_graphics::{
    geometry::{Point, Size},
    image::GetPixel,
    mono_font::{ascii::FONT_4X6, MonoFont},
    pixelcolor::{raw::RawU16, BinaryColor, Rgb565},
    prelude::*,
    primitives::Rectangle,
};

fn sx(x: i32) -> i32 {
    (x * 4).div_euclid(5)
}

fn sy(y: i32) -> i32 {
    (y * 5).div_euclid(4)
}

/// The scaled rectangle. Neighbours stay flush, and nothing vanishes.
fn area(x: i32, y: i32, w: i32, h: i32) -> Rectangle {
    let (x0, y0) = (sx(x), sy(y));
    let width = if w > 0 { (sx(x + w) - x0).max(1) } else { 0 };
    let height = sy(y + h) - y0;
    Rectangle::new(Point::new(x0, y0), Size::new(width as u32, height as u32))
}

pub fn fill_rect<D: DrawTarget<Color = Rgb565>>(
    lcd: &mut D, x: i16, y: i16, w: u16, h: u16, color: Rgb565,
) {
    lcd.fill_solid(&area(x as i32, y as i32, w as i32, h as i32), color).ok();
}

pub fn blit<D: DrawTarget<Color = Rgb565>>(
    lcd: &mut D, x: i16, y: i16, w: u16, h: u16, px: &[u16],
) {
    let (x, y, w, h) = (x as i32, y as i32, w as i32, h as i32);
    let to = area(x, y, w, h);
    lcd.fill_contiguous(&to, to.points().map(|p| {
        let col = ((p.x * 5 + 2).div_euclid(4) - x).clamp(0, w - 1);
        let row = ((p.y * 4 + 2).div_euclid(5) - y).clamp(0, h - 1);
        let raw = px.get((row * w + col) as usize).copied().unwrap_or(0);
        Rgb565::from(RawU16::new(raw))
    }))
    .ok();
}

/// `big` is the 9x18 font and `small` the 5x8 one. Returns the x after the
/// text, in the app's own coordinates.
pub fn text<D: DrawTarget<Color = Rgb565>>(
    lcd: &mut D, s: &str, x: i16, y: i16, font: u8, fg: Rgb565, bg: Rgb565,
    big: &MonoFont<'_>, small: &MonoFont<'_>,
) -> u16 {
    // The cell the app expects, and the font that fits it once scaled.
    let (w, h, f) = match font {
        2 => (9, 18, big),
        1 => (6, 10, small),
        _ => (5, 8, &FONT_4X6),
    };
    let glyph = f.character_size;
    let per_row = f.image.size().width / glyph.width;
    let mut x = x as i32;
    for c in s.chars() {
        let to = area(x, y as i32, w, h);
        let index = f.glyph_mapping.index(c) as u32;
        let left = (index % per_row * glyph.width) as i32;
        let top = (index / per_row * glyph.height) as i32;
        let pad = (to.size.height as i32 - glyph.height as i32) / 2;
        let lit = |col: i32, row: i32| {
            (0..glyph.width as i32).contains(&col)
                && (0..glyph.height as i32).contains(&row)
                && f.image.pixel(Point::new(left + col, top + row)) == Some(BinaryColor::On)
        };
        lcd.fill_contiguous(&to, to.points().map(|p| {
            let (col, row) = (p.x - to.top_left.x, p.y - to.top_left.y - pad);
            let on = if font == 2 {
                // Nine columns into seven: every fifth joins its neighbour, so
                // no stroke is lost.
                let from = (col * 5 + 3) / 4;
                lit(from, row) || (sx(from + 1) == col && lit(from + 1, row))
            } else {
                lit(col, row)
            };
            if on { fg } else { bg }
        }))
        .ok();
        x += w;
    }
    x as u16
}
