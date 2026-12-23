//! The menu list of the older UIs and Kestrel: `../list.rs` with its looks moved to `list_style`.

use core::fmt::Write as _;
use embedded_graphics::mono_font::MonoTextStyle;
use crate::ui::fonts::FONT_6X10;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;
use embedded_graphics::text::Text;

use super::list_style::{row, text_color_on, txt, MENU_FONT, RIGHT_MARGIN, TEXT_X, VALUE_X};
pub(super) use super::list_style::title_bar;
use super::theme;
use super::{TextBuf, SCREEN_H, SCREEN_W};


pub(super) const ROW_HEIGHT: i32 = FONT_6X10.character_size.height as i32 + 4;
pub(super) const TITLE_HEIGHT: i32 = ROW_HEIGHT;
const LIST_TOP: i32 = TITLE_HEIGHT;
#[cfg(not(feature = "ui-kestrel"))]
const BOTTOM: i32 = 0;
#[cfg(feature = "ui-kestrel")]
use super::list_style::BOTTOM;
pub(super) const VISIBLE_ROWS: usize = ((SCREEN_H - LIST_TOP - BOTTOM) / ROW_HEIGHT) as usize;

const ARROW_GAP: i32 = 6;
const CHAR_WIDTH: i32 = (MENU_FONT.character_size.width + MENU_FONT.character_spacing) as i32;

const TITLE_MAX: usize = 16;
const VALUE_MAX: usize = 18;

pub(crate) trait ListSource {
    fn row_count(&mut self) -> usize;
    /// Raw flash read, for the menu backdrop.
    fn read_flash(&mut self, addr: u32, buf: &mut [u8]);
    fn label(&mut self, index: usize, w: &mut dyn core::fmt::Write);
    fn value(&mut self, _index: usize, _w: &mut dyn core::fmt::Write) -> bool {
        false
    }
    fn cursor(&mut self, _index: usize) -> Option<usize> {
        None
    }
}

pub(crate) struct Cache {
    /// The theme it was drawn in; SETTINGS changes that under its own list.
    theme: u8,
    title: Option<TitleKey>,
    /// The selected row and how many there were. Small, because the app arena
    /// starts where the firmware's statics end (see `memory.x`).
    at: Option<(u16, u16)>,
    sel: Option<SelRender>,
}

#[derive(Clone, Copy, PartialEq)]
struct TitleKey {
    len: u8,
    buf: [u8; TITLE_MAX],
}

impl TitleKey {
    fn of(title: &str) -> Self {
        let b = title.as_bytes();
        let n = b.len().min(TITLE_MAX);
        let mut buf = [0u8; TITLE_MAX];
        buf[..n].copy_from_slice(&b[..n]);
        TitleKey { len: n as u8, buf }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct SelRender {
    show_arrows: bool,
    value: TextBuf<VALUE_MAX>,
    cursor: Option<usize>,
}

fn render_sel(
    source: &mut dyn ListSource,
    selected: usize,
    show_arrows: bool,
) -> SelRender {
    let mut value: TextBuf<VALUE_MAX> = TextBuf::new();
    let has_value = source.value(selected, &mut value);
    let cursor = if has_value {
        source.cursor(selected)
    } else {
        None
    };
    SelRender {
        show_arrows,
        value,
        cursor,
    }
}

impl Cache {
    pub fn new() -> Self {
        Cache {
            theme: theme::loaded(),
            title: None,
            at: None,
            sel: None,
        }
    }

    fn matches_title(&self, title: &str) -> bool {
        match self.title {
            Some(k) => {
                let n = k.len as usize;
                title.len() == n && k.buf[..n] == title.as_bytes()[..n]
            }
            None => false,
        }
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
    if cache.theme != theme::loaded() {
        *cache = Cache::new();
    }
    let total = source.row_count();
    let top = scroll_top(total, selected);

    let title_changed = !cache.matches_title(title);

    if let Some((prev_selected, prev_total)) = cache.at.filter(|_| !title_changed) {
        let (prev_selected, prev_total) = (prev_selected as usize, prev_total as usize);
        let prev_top = scroll_top(prev_total, prev_selected);

        // The title carries the position counter.
        if selected != prev_selected || total != prev_total {
            draw_title(lcd, title, selected, total);
        }
        if top != prev_top || total != prev_total {
            for slot in 0..VISIBLE_ROWS {
                draw_row(
                    lcd,
                    source,
                    top + slot,
                    selected,
                    show_arrows,
                    total,
                    slot,
                );
            }
        } else if selected != prev_selected {
            draw_row(
                lcd,
                source,
                prev_selected,
                selected,
                show_arrows,
                total,
                slot_of(prev_selected, top),
            );
            draw_row(
                lcd,
                source,
                selected,
                selected,
                show_arrows,
                total,
                slot_of(selected, top),
            );
        } else {
            if cache.sel != Some(render_sel(source, selected, show_arrows)) {
                draw_row(
                    lcd,
                    source,
                    selected,
                    selected,
                    show_arrows,
                    total,
                    slot_of(selected, top),
                );
            }
        }
    } else {
        draw_full(lcd, title, source, selected, show_arrows, total, top);
    }

    cache.title = Some(TitleKey::of(title));
    cache.at = Some((selected as u16, total as u16));
    cache.sel = Some(render_sel(source, selected, show_arrows));
}

fn slot_of(index: usize, top: usize) -> usize {
    index - top
}

fn draw_full<D>(
    lcd: &mut D,
    title: &str,
    source: &mut dyn ListSource,
    selected: usize,
    show_arrows: bool,
    total: usize,
    top: usize,
) where
    D: DrawTarget<Color = Rgb565>,
{
    fill(lcd, 0, 0, SCREEN_W, SCREEN_H, theme::t().bg);
    draw_title(lcd, title, selected, total);

    for slot in 0..VISIBLE_ROWS {
        draw_row(lcd, source, top + slot, selected, show_arrows, total, slot);
    }
    #[cfg(feature = "ui-original")]
    super::list_style::page(lcd, &mut |addr, buf| source.read_flash(addr, buf), LIST_TOP + VISIBLE_ROWS as i32 * ROW_HEIGHT);
    #[cfg(feature = "ui-kestrel")]
    super::list_style::hint(lcd, "^v      MENU    EXIT", "   Move      OK      Back");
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

fn draw_title<D>(lcd: &mut D, title: &str, selected: usize, total: usize)
where
    D: DrawTarget<Color = Rgb565>,
{
    let mut pos: TextBuf<10> = TextBuf::new();
    if total > 1 {
        super::num(&mut pos, selected as u32 + 1, 1);
        pos.write_str("/").ok();
        super::num(&mut pos, total as u32, 1);
    }
    title_bar(lcd, title, pos.as_str());
    #[cfg(feature = "ui-kestrel")]
    super::list_style::scroll_bar(lcd, scroll_top(total, selected), total);
}

fn draw_row<D>(
    lcd: &mut D,
    source: &mut dyn ListSource,
    index: usize,
    selected: usize,
    show_arrows: bool,
    total: usize,
    slot: usize,
) where
    D: DrawTarget<Color = Rgb565>,
{
    let row_top = LIST_TOP + slot as i32 * ROW_HEIGHT;
    let (color, fg) = row(lcd, source, row_top, index < total, index == selected);
    if index >= total {
        return;
    }
    let is_selected = index == selected;
    let baseline = row_top + FONT_6X10.baseline as i32 + 2;

    let mut label: TextBuf<20> = TextBuf::new();
    source.label(index, &mut label);
    let label_is_empty = label.as_str().is_empty();

    if !label_is_empty {
        txt(lcd, label.as_str(), TEXT_X, baseline, color);
    }

    let mut value: TextBuf<18> = TextBuf::new();
    if source.value(index, &mut value) {
        if let Some(cursor) = source.cursor(index) {
            if label_is_empty {
                draw_value_with_cursor_left(
                    lcd,
                    value.as_str(),
                    cursor,
                    row_top,
                    baseline,
                    fg,
                );
            } else {
                draw_value_with_cursor(
                    lcd,
                    value.as_str(),
                    cursor,
                    row_top,
                    baseline,
                    fg,
                );
            }
        } else if is_selected && show_arrows {
            draw_editing_value(lcd, value.as_str(), row_top, fg);
        } else if label_is_empty {
            draw_value_left(lcd, value.as_str(), baseline, fg);
        } else {
            draw_value(lcd, value.as_str(), baseline, fg);
        }
    }
}

fn scroll_top(total: usize, selected: usize) -> usize {
    if total <= VISIBLE_ROWS {
        return 0;
    }
    let half = VISIBLE_ROWS / 2;
    selected.saturating_sub(half).min(total - VISIBLE_ROWS)
}

pub(super) fn draw_value<D>(lcd: &mut D, text: &str, baseline_y: i32, fg: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    let width =
        text.chars().count() as i32 * CHAR_WIDTH;
    let x = SCREEN_W - RIGHT_MARGIN - width;
    txt(lcd, text, x, baseline_y, fg);
}

fn draw_value_left<D>(lcd: &mut D, text: &str, baseline_y: i32, fg: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    txt(lcd, text, VALUE_X, baseline_y, fg);
}

fn draw_value_with_cursor<D>(
    lcd: &mut D,
    text: &str,
    cursor_index: usize,
    row_top: i32,
    baseline_y: i32,
    fg: Rgb565,
) where
    D: DrawTarget<Color = Rgb565>,
{
    draw_value(lcd, text, baseline_y, fg);

    let char_w = CHAR_WIDTH;
    let width = text.chars().count() as i32 * char_w;
    let x0 = SCREEN_W - RIGHT_MARGIN - width;

    draw_cursor_box(lcd, text, cursor_index, x0, row_top, baseline_y, fg);
}

fn draw_value_with_cursor_left<D>(
    lcd: &mut D,
    text: &str,
    cursor_index: usize,
    row_top: i32,
    baseline_y: i32,
    fg: Rgb565,
) where
    D: DrawTarget<Color = Rgb565>,
{
    draw_value_left(lcd, text, baseline_y, fg);
    draw_cursor_box(lcd, text, cursor_index, VALUE_X, row_top, baseline_y, fg);
}

fn draw_cursor_box<D>(
    lcd: &mut D,
    text: &str,
    cursor_index: usize,
    x0: i32,
    row_top: i32,
    baseline_y: i32,
    fg: Rgb565,
) where
    D: DrawTarget<Color = Rgb565>,
{
    let char_w = CHAR_WIDTH;

    let ch = text.chars().nth(cursor_index).unwrap_or(' ');
    let cursor_x = x0 + cursor_index as i32 * char_w;
    let inverted = text_color_on(fg);
    fill(lcd, cursor_x, row_top + 1, char_w, ROW_HEIGHT - 1, fg);

    let mut ch_buf = [0u8; 4];
    Text::new(
        ch.encode_utf8(&mut ch_buf),
        Point::new(cursor_x, baseline_y),
        MonoTextStyle::new(&MENU_FONT, inverted),
    )
    .draw(lcd)
    .ok();
}

/// `'^'`/`'v'` glyphs stand in for up/down arrow triangles
fn draw_editing_value<D>(lcd: &mut D, text: &str, row_top: i32, fg: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    let char_w = CHAR_WIDTH;
    let value_width = text.chars().count() as i32 * char_w;
    let total_width = char_w + ARROW_GAP + value_width + ARROW_GAP + char_w;
    let start_x = SCREEN_W - RIGHT_MARGIN - total_width;
    let baseline = row_top + FONT_6X10.baseline as i32 + 2;
    let style = MonoTextStyle::new(&MENU_FONT, fg);

    Text::new("^", Point::new(start_x, baseline), style)
        .draw(lcd)
        .ok();

    let value_x = start_x + char_w + ARROW_GAP;
    Text::new(text, Point::new(value_x, baseline), style)
        .draw(lcd)
        .ok();

    let down_x = value_x + value_width + ARROW_GAP;
    Text::new("v", Point::new(down_x, baseline), style)
        .draw(lcd)
        .ok();
}
