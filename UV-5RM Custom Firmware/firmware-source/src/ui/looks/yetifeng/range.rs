//! The CUSTOM RANGE page of bryceroyal's Yetifeng5RM firmware (GPL-3.0).

use super::font::text;
use super::list::{draw_title, fill};
use super::modes::RangeSnapshot;
use super::{freq_text, num, theme, TextBuf, SCREEN_H, SCREEN_W};
use crate::app;
use core::fmt::Write as _;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;

const RH: i32 = 8;

#[inline(always)]
pub(super) fn draw<D>(lcd: &mut D, _app: &mut app::App, snap: &RangeSnapshot)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    fill(lcd, 0, 0, SCREEN_W, SCREEN_H, t.bg);
    draw_title(lcd, "RANGE");
    text(lcd, "MHZ", 55, RH - 1, 1, t.dim, t.bg);
    for (stage, label, hz, row) in [(0, "START", snap.lo, 3), (1, "STOP", snap.hi, 6)] {
        let active = snap.stage == stage;
        let color = if active { t.accent } else { t.text };
        let mut value: TextBuf<8> = TextBuf::new();
        if active && snap.typed_len > 0 {
            value.write_str(snap.typed.as_str()).ok();
        } else {
            freq_text(&mut value, hz, 3);
        }
        text(lcd, label, 0, row * RH, 1, color, t.bg);
        text(lcd, value.as_str(), 60, row * RH, 2, color, t.bg);
    }
    let mut step: TextBuf<20> = TextBuf::new();
    step.write_str("STEP ").ok();
    num(&mut step, snap.step / 100, 1);
    step.write_str(".").ok();
    num(&mut step, snap.step % 100, 2);
    step.write_str(" KHZ UP/DN").ok();
    text(lcd, step.as_str(), 0, 9 * RH, 1, t.text, t.bg);
    if snap.err {
        text(lcd, "BAD RANGE, TRY AGAIN", 0, 11 * RH, 1, t.alert, t.bg);
    }
    text(lcd, "MENU NEXT  EXIT BACK", 0, 15 * RH, 1, t.dim, t.bg);
}
