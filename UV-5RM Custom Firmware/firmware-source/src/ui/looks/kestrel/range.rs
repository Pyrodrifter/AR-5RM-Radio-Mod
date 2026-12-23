//! The custom range page of polystirenman's Kestrel firmware (GPL-3.0).

use super::font::{text, width, FONT_FREQ};
use super::list::{fill, TITLE_HEIGHT};
use super::list_style::{hint, title_bar};
use super::modes::RangeSnapshot;
use super::standby::{card, put_step};
use super::{freq_text, theme, TextBuf, SCREEN_H, SCREEN_W};
use crate::app;
use crate::ui::fonts::FONT_6X10;
use core::fmt::Write as _;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;

const CARD_H: i32 = 31;

#[inline(always)]
pub(super) fn draw<D>(lcd: &mut D, _app: &mut app::App, snap: &RangeSnapshot)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    title_bar(lcd, "Custom range", "MHz");
    fill(lcd, 0, TITLE_HEIGHT, SCREEN_W, SCREEN_H - TITLE_HEIGHT, t.bg);
    hint(lcd, "MENU      ^v      EXIT", "     Next    Step      Back");
    for (stage, label, hz, top) in [(0, "Start", snap.lo, 17), (1, "Stop", snap.hi, 51)] {
        let active = snap.stage == stage;
        let (edge, back) = if active { (t.accent, t.card) } else { (t.line, t.bg) };
        fill(lcd, 0, top, SCREEN_W, CARD_H, back);
        card(lcd, 0, top, SCREEN_W, CARD_H, edge, t.bg);
        fill(lcd, 4, top + 4, width(label, &FONT_6X10) + 3, 10, edge);
        text(lcd, label, &FONT_6X10, 6, top + 12, if active { t.bg } else { t.text }, None);
        let typing = active && snap.typed_len > 0;
        let mut value: TextBuf<8> = TextBuf::new();
        if typing {
            value.write_str(snap.typed.as_str()).ok();
        } else {
            freq_text(&mut value, hz, 3);
        }
        let color = if typing { t.warn } else if active { t.text } else { t.dim };
        text(lcd, value.as_str(), &FONT_FREQ, SCREEN_W - 6 - width(value.as_str(), &FONT_FREQ), top + 25, color, None);
    }
    // What the scan will cover.
    if snap.err || snap.hi <= snap.lo {
        text(lcd, "Start must be below stop", &FONT_6X10, 4, 96, t.alert, None);
    } else {
        let mut line: TextBuf<20> = TextBuf::new();
        line.write_str("Span ").ok();
        freq_text(&mut line, snap.hi - snap.lo, 3);
        line.write_str(" MHz").ok();
        text(lcd, line.as_str(), &FONT_6X10, 4, 96, t.text, None);
    }
    let mut line: TextBuf<20> = TextBuf::new();
    line.write_str("Step ").ok();
    put_step(&mut line, snap.step);
    text(lcd, line.as_str(), &FONT_6X10, 4, 108, t.dim, None);
}
