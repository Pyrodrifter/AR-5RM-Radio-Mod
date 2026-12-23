//! The menus of the UIs in this folder. This is what they share: which rows are in
//! view, what has to be drawn again, and where the text goes. How a title and a row
//! look is in each face's own file: `MENU`, `menu_base`, `menu_title` and `menu_row`.

use super::standby::{menu_base, menu_row, menu_title, Inks, MENU};
use super::{num, theme, TextBuf, SCREEN_H, SCREEN_W};
use crate::ui::fonts::{FONT_6X10, FONT_9X18};
use core::fmt::Write as _;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;
use embedded_graphics::text::{Baseline, Text};

const VISIBLE_ROWS: usize = ((SCREEN_H - MENU.top - MENU.foot) / MENU.row) as usize;
const TITLE_MAX: usize = 16;
const VALUE_MAX: usize = 18;

pub(crate) trait ListSource {
    fn row_count(&mut self) -> usize;
    /// Raw flash read, for the menu backdrop of other UIs.
    #[allow(dead_code)]
    fn read_flash(&mut self, addr: u32, buf: &mut [u8]);
    fn label(&mut self, index: usize, w: &mut dyn core::fmt::Write);
    fn value(&mut self, _index: usize, _w: &mut dyn core::fmt::Write) -> bool {
        false
    }
    fn cursor(&mut self, _index: usize) -> Option<usize> {
        None
    }
}

/// As large as the current UI's, because the app arena starts where the firmware's
/// statics end (see `memory.x`).
pub(crate) struct Cache {
    /// The theme it was drawn in; SETTINGS changes that under its own list.
    theme: u8,
    title: Option<(u8, [u8; TITLE_MAX])>,
    /// The selected row and how many there were.
    at: Option<(u16, u16)>,
    sel: Option<(bool, TextBuf<VALUE_MAX>, Option<usize>)>,
}

impl Cache {
    pub fn new() -> Self {
        Cache { theme: theme::loaded(), title: None, at: None, sel: None }
    }
}

#[inline(never)]
pub(super) fn fill<D>(lcd: &mut D, x: i32, y: i32, w: i32, h: i32, color: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    if w > 0 && h > 0 {
        lcd.fill_solid(&Rectangle::new(Point::new(x, y), Size::new(w as u32, h as u32)), color).ok();
    }
}

fn scroll_top(total: usize, selected: usize) -> usize {
    selected.saturating_sub(VISIBLE_ROWS / 2).min(total.saturating_sub(VISIBLE_ROWS))
}

pub(crate) fn draw_list<D>(lcd: &mut D, title: &str, source: &mut dyn ListSource, selected: usize, show_arrows: bool, cache: &mut Cache)
where
    D: DrawTarget<Color = Rgb565>,
{
    let mut key = (title.len() as u8, [0; TITLE_MAX]);
    for (to, from) in key.1.iter_mut().zip(title.bytes()) {
        *to = from;
    }
    let total = source.row_count();
    let top = scroll_top(total, selected);
    let mut value = TextBuf::new();
    let has_value = source.value(selected, &mut value);
    let sel = (show_arrows, value, if has_value { source.cursor(selected) } else { None });

    let before = cache.at.filter(|_| cache.theme == theme::loaded() && cache.title == Some(key));
    let (was, was_total) = before.map_or((selected, total), |(a, b)| (a as usize, b as usize));
    let moved = (was, was_total) != (selected, total);
    if before.is_none() {
        fill(lcd, 0, 0, SCREEN_W, SCREEN_H, theme::t().bg);
        menu_base(lcd);
    }
    if before.is_none() || moved {
        // The title carries the position counter.
        let mut at: TextBuf<VALUE_MAX> = TextBuf::new();
        if total > 1 {
            num(&mut at, selected as u32 + 1, 1);
            at.write_str("/").ok();
            num(&mut at, total as u32, 1);
        }
        title_bar(lcd, title, at.as_str());
    }
    let all = before.is_none() || total != was_total || top != scroll_top(was_total, was) || MENU.wheel && moved;
    for slot in 0..VISIBLE_ROWS {
        let index = top + slot;
        if all || moved && index == was || index == selected && (moved || cache.sel != Some(sel)) {
            draw_row(lcd, source, index, selected, show_arrows, total, MENU.top + slot as i32 * MENU.row);
        }
    }
    *cache = Cache { theme: theme::loaded(), title: Some(key), at: Some((selected as u16, total as u16)), sel: Some(sel) };
}

/// Text in cells `cell` wide, in the middle of a strip.
#[inline(never)]
fn write<D>(lcd: &mut D, s: &str, x: i32, (y, h): (i32, i32), cell: i32, color: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    let (mut font, high) = if MENU.big && cell == 9 { (FONT_9X18, 18) } else { (FONT_6X10, 10) };
    font.character_spacing = (cell == 7) as u32;
    Text::with_baseline(s, Point::new(x, y + (h - high) / 2), MonoTextStyle::new(&font, color), Baseline::Top).draw(lcd).ok();
}

/// One text at each end of a strip, in the largest letters that leave a gap between
/// them. Returns where the right one starts and how wide its letters are, or the
/// left one's if there is only that.
#[inline(never)]
fn pair<D>(lcd: &mut D, left: &str, right: &str, strip: (i32, i32), (ink, sub, _): Inks) -> (i32, i32)
where
    D: DrawTarget<Color = Rgb565>,
{
    let end = SCREEN_W - MENU.right;
    let (n, m) = (left.len() as i32, right.len() as i32);
    let room = end - MENU.left - if m > 0 { 3 } else { 0 };
    let mut size = (6, 6);
    for (a, b) in [(7, 7), (9, 6), (9, 9)] {
        if (a < 9 || MENU.big && strip.1 >= 18) && n * a + m * b + if m > 0 { 4 } else { 0 } <= room {
            size = (a, b);
        }
    }
    let x = end - m * size.1;
    let fits = ((room - m * size.1) / size.0).max(0) as usize;
    write(lcd, left.get(..fits).unwrap_or(left), MENU.left, strip, size.0, ink);
    write(lcd, right, x, strip, size.1, sub);
    if m > 0 { (x, size.1) } else { (MENU.left, size.0) }
}

/// The bar at the top of a screen, with `right` at its other end if there is room.
#[inline(never)]
pub(super) fn title_bar<D>(lcd: &mut D, name: &str, right: &str)
where
    D: DrawTarget<Color = Rgb565>,
{
    let inks = menu_title(lcd, name.len() as i32);
    let long = (name.len() + right.len() + 1) as i32 * 6 > SCREEN_W - MENU.left - MENU.right;
    pair(lcd, name, if long { "" } else { right }, MENU.title, inks);
}

fn draw_row<D>(lcd: &mut D, source: &mut dyn ListSource, index: usize, selected: usize, show_arrows: bool, total: usize, y: i32)
where
    D: DrawTarget<Color = Rgb565>,
{
    if index >= total {
        menu_row(lcd, y, index as i32, None);
        return;
    }
    let away = index as i32 - selected as i32;
    let (ink, sub, bg) = menu_row(lcd, y, index as i32, Some(away));
    let strip = (y, MENU.row - MENU.gap);

    let mut label: TextBuf<24> = TextBuf::new();
    source.label(index, &mut label);
    let mut value: TextBuf<24> = TextBuf::new();
    let cursor = if source.value(index, &mut value) { source.cursor(index) } else { None };
    if show_arrows && away == 0 && cursor.is_none() && !value.as_str().is_empty() {
        // These two stand in for triangles, around a value that is being changed.
        let mut s: TextBuf<24> = TextBuf::new();
        for part in ["^ ", value.as_str(), " v"] {
            s.write_str(part).ok();
        }
        value = s;
    }
    let s = value.as_str();
    let (x, cell) = if label.as_str().is_empty() {
        pair(lcd, s, "", strip, (sub, sub, bg))
    } else {
        pair(lcd, label.as_str(), s, strip, (ink, sub, bg))
    };
    if let Some(at) = cursor {
        // The character under the cursor, on a block.
        let x = x + at as i32 * cell;
        fill(lcd, x, y, cell, strip.1, sub);
        write(lcd, s.get(at..at + 1).unwrap_or(" "), x, strip, cell, bg);
    }
}
