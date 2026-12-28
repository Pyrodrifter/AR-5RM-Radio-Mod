//! The radio's fonts and text drawing. embedded-graphics' own text takes 3 KB
//! of program memory for features no screen here uses (several lines, other
//! alphabets, underlines); this draws the same pixels.
//!
//! font_5x8.raw and font_9x18.raw are X11's (public domain), as embedded-graphics
//! ships them. The 6x10 one is X11's with a rounded zero in place of its diamond,
//! which looks odd at the 3x size of the home-screen frequency.

use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;

/// Letters of one width in rows of 16, one bit per pixel, each row of pixels
/// starting on a byte.
#[derive(Clone, Copy)]
pub(crate) struct MonoFont {
    pub image: &'static [u8],
    /// Letters side by side in the picture.
    pub columns: u8,
    /// The first letter, how many there are, and which stands in for others.
    pub first: u8,
    pub count: u8,
    pub other: u8,
    pub character_size: Size,
    pub character_spacing: u32,
    pub baseline: u32,
}

const ASCII: MonoFont = MonoFont {
    image: &[],
    columns: 16,
    first: b' ',
    count: 95,
    other: b'?' - b' ',
    character_size: Size::new(0, 0),
    character_spacing: 0,
    baseline: 0,
};

pub(crate) const FONT_5X8: MonoFont = MonoFont {
    image: include_bytes!("font_5x8.raw"),
    character_size: Size::new(5, 8),
    baseline: 6,
    ..ASCII
};

pub(crate) const FONT_6X10: MonoFont = MonoFont {
    image: include_bytes!("font_6x10.raw"),
    character_size: Size::new(6, 10),
    baseline: 7,
    ..ASCII
};

/// With `ui-rounded`, Nunito ExtraBold drawn into the 9x18 font's cells, with its
/// metrics. Attribution and terms are in looks/rounded/Nunito-OFL.txt.
pub(crate) const FONT_9X18: MonoFont = MonoFont {
    #[cfg(not(feature = "ui-rounded"))]
    image: include_bytes!("font_9x18.raw"),
    #[cfg(feature = "ui-rounded")]
    image: include_bytes!("looks/rounded/rounded_9x18.raw"),
    character_size: Size::new(9, 18),
    baseline: 13,
    ..ASCII
};

impl MonoFont {
    /// Whether the pixel `x`, `y` of a letter is set.
    #[inline(never)]
    pub fn lit(&self, letter: u8, x: i32, y: i32) -> bool {
        let mut at = letter.wrapping_sub(self.first);
        if at >= self.count {
            at = self.other;
        }
        let (w, columns) = (self.character_size.width, self.columns as u32);
        let x = at as u32 % columns * w + x as u32;
        let y = at as u32 / columns * self.character_size.height + y as u32;
        let row = (columns * w).div_ceil(8);
        self.image.get((y * row + x / 8) as usize).is_some_and(|b| b << (x % 8) & 0x80 != 0)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct MonoTextStyle<'a> {
    pub font: &'a MonoFont,
    pub color: Rgb565,
    /// Fills the letters' cells; without it, what is there shows between them.
    pub background_color: Option<Rgb565>,
}

impl<'a> MonoTextStyle<'a> {
    pub fn new(font: &'a MonoFont, color: Rgb565) -> Self {
        MonoTextStyle { font, color, background_color: None }
    }
}

#[allow(dead_code)] // Some UIs only place text by its baseline.
pub(crate) enum Baseline {
    Top,
}

pub(crate) struct Text<'a> {
    text: &'a str,
    /// The top left corner.
    x: i32,
    y: i32,
    style: MonoTextStyle<'a>,
}

/// The set pixels of one letter, from the top left on.
struct Lit<'a> {
    font: &'a MonoFont,
    letter: u8,
    x: i32,
    y: i32,
    at: i32,
}

impl Iterator for Lit<'_> {
    type Item = Point;
    #[inline(never)]
    fn next(&mut self) -> Option<Point> {
        let size = self.font.character_size;
        let w = size.width as i32;
        while self.at < w * size.height as i32 {
            let (px, py) = (self.at % w, self.at / w);
            self.at += 1;
            if self.font.lit(self.letter, px, py) {
                return Some(Point::new(self.x + px, self.y + py));
            }
        }
        None
    }
}

impl<'a> Text<'a> {
    /// `at` is the left end of the baseline.
    #[allow(dead_code)]
    pub fn new(text: &'a str, at: Point, style: MonoTextStyle<'a>) -> Self {
        Text { text, x: at.x, y: at.y - style.font.baseline as i32, style }
    }

    #[allow(dead_code)]
    pub fn with_baseline(text: &'a str, at: Point, style: MonoTextStyle<'a>, _: Baseline) -> Self {
        Text { text, x: at.x, y: at.y, style }
    }

    pub fn draw<D>(&self, lcd: &mut D) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = Rgb565>,
    {
        let MonoTextStyle { font, color, background_color } = self.style;
        let size = font.character_size;
        let (mut x, y) = (self.x, self.y);
        for letter in self.text.bytes() {
            if let Some(bg) = background_color {
                let w = size.width as i32;
                let cell = Rectangle::new(Point::new(x, y), size);
                lcd.fill_contiguous(
                    &cell,
                    (0..w * size.height as i32).map(|at| if font.lit(letter, at % w, at / w) { color } else { bg }),
                )?;
            } else {
                lcd.draw_iter(Lit { font, letter, x, y, at: 0 }.map(|p| Pixel(p, color)))?;
            }
            x += (size.width + font.character_spacing) as i32;
        }
        Ok(())
    }
}
