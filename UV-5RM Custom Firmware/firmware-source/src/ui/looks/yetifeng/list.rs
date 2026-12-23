//! The menus of bryceroyal's Yetifeng5RM firmware (GPL-3.0): seven rows of
//! large text, the selected one a solid block.

use super::font::{quiet, text};
use super::theme;
use super::{TextBuf, SCREEN_H, SCREEN_W};
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;

const ROW_HEIGHT: i32 = 16;
const VISIBLE_ROWS: usize = ((SCREEN_H - ROW_HEIGHT) / ROW_HEIGHT) as usize;
const TITLE_MAX: usize = 16;
const VALUE_MAX: usize = 18;

pub(crate) trait ListSource {
    fn row_count(&mut self) -> usize;
    /// Raw flash read, for a menu backdrop. This UI has none.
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

/// What is on the screen. Small, because the app arena starts where the
/// firmware's statics end (see `memory.x`).
pub(crate) struct Cache {
    /// The theme it was drawn in; SETTINGS changes that under its own list.
    theme: u8,
    title: TextBuf<TITLE_MAX>,
    /// The selected row and how many there were.
    at: Option<(u16, u16)>,
    row: Option<Row>,
}

/// The selected row's value, as drawn.
#[derive(Clone, Copy, PartialEq)]
struct Row {
    arrows: bool,
    value: TextBuf<VALUE_MAX>,
    cursor: Option<usize>,
}

impl Row {
    fn read(source: &mut dyn ListSource, index: usize, arrows: bool) -> Self {
        let mut value = TextBuf::new();
        let cursor = if source.value(index, &mut value) { source.cursor(index) } else { None };
        Row { arrows, value, cursor }
    }
}

impl Cache {
    pub fn new() -> Self {
        Cache { theme: theme::loaded(), title: TextBuf::new(), at: None, row: None }
    }
}

pub(crate) fn draw_list<D>(
    lcd: &mut D,
    title: &str,
    source: &mut dyn ListSource,
    selected: usize,
    show_arrows: bool,
    cache: &mut Cache,
) where
    D: DrawTarget<Color = Rgb565>,
{
    use core::fmt::Write;
    let mut name = TextBuf::new();
    name.write_str(title).ok();
    if cache.theme != theme::loaded() || cache.title != name {
        *cache = Cache::new();
        cache.title = name;
    }
    let total = source.row_count();
    let top = scroll_top(total, selected);
    let row = Row::read(source, selected, show_arrows);
    // Which rows to draw: all of them, or the ones that lost or have the
    // selection, or the selected one if its value changed.
    let (all, before) = match cache.at {
        Some((s, t)) => (t as usize != total || scroll_top(total, s as usize) != top, s as usize),
        None => {
            draw_title(lcd, name.as_str());
            (true, 0)
        }
    };
    let changed = before != selected || cache.row != Some(row);
    for index in top..top + VISIBLE_ROWS {
        if all || changed && (index == selected || index == before) {
            draw_row(lcd, source, index, total, index == selected, show_arrows, ROW_HEIGHT * (1 + index - top) as i32);
        }
    }
    cache.at = Some((selected as u16, total as u16));
    cache.row = Some(row);
}

fn scroll_top(total: usize, selected: usize) -> usize {
    selected.saturating_sub(VISIBLE_ROWS / 2).min(total.saturating_sub(VISIBLE_ROWS))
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

/// A title over a rule, on rows 0 and 1 of the text grid.
#[inline(never)]
pub(super) fn draw_title<D>(lcd: &mut D, title: &str)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    fill(lcd, 0, 0, SCREEN_W, ROW_HEIGHT, t.bg);
    text(lcd, title, 0, 0, 2, t.accent, t.bg);
    fill(lcd, 0, ROW_HEIGHT - 1, SCREEN_W, 1, t.line);
}

fn draw_row<D>(lcd: &mut D, source: &mut dyn ListSource, index: usize, total: usize, selected: bool, arrows: bool, y: i32)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let used = index < total;
    let (fg, bg) = if used && selected { (t.bg, t.accent) } else { (quiet(), t.bg) };
    fill(lcd, 0, y, SCREEN_W, ROW_HEIGHT, bg);
    if !used {
        return;
    }
    use core::fmt::Write;
    let mut label: TextBuf<20> = TextBuf::new();
    source.label(index, &mut label);
    let label = label.as_str();
    let row = Row::read(source, index, selected && arrows);
    let mut value: TextBuf<{ VALUE_MAX + 2 }> = TextBuf::new();
    // '^' and 'v' stand in for arrows around a value being changed.
    let arrows = row.arrows && row.cursor.is_none() && !row.value.as_str().is_empty();
    value.write_str(if arrows { "^" } else { "" }).ok();
    value.write_str(row.value.as_str()).ok();
    value.write_str(if arrows { "v" } else { "" }).ok();
    let value = value.as_str();

    // Large text, unless the row is too long for it: then the value is small,
    // and the label too if that isn't enough.
    let cells = |label_size: i32, value_size: i32| label.len() as i32 * label_size + value.len() as i32 * value_size;
    let gap = (!label.is_empty() && !value.is_empty()) as i32;
    let value_size = if cells(2, 2) + gap <= 32 { 2 } else { 1 };
    let label_size = if cells(2, value_size) + gap <= 32 { 2 } else { 1 };
    let top = |size: i32| y + if size == 1 { 4 } else { 0 };
    text(lcd, label, 0, top(label_size), label_size, fg, bg);
    let x = if label.is_empty() { 0 } else { SCREEN_W - value.len() as i32 * 5 * value_size };
    if x > 0 || label.is_empty() {
        text(lcd, value, x, top(value_size), value_size, fg, bg);
    }
    if let Some(at) = row.cursor {
        // The character under the cursor, in a block the row's height.
        let x = x + at as i32 * 5 * value_size;
        fill(lcd, x, y, 5 * value_size, ROW_HEIGHT, fg);
        text(lcd, value.get(at..at + 1).unwrap_or(" "), x, top(value_size), value_size, bg, fg);
    }
}
