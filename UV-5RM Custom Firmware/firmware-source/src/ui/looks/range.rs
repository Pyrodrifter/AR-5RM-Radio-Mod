//! The CUSTOM RANGE page of the older UIs.

use super::list_style::{page, page_colors};
use crate::ui::fonts::{FONT_6X10, FONT_9X18};
use super::modes::RangeSnapshot;
use super::theme;
use super::{TextBuf, SCREEN_H};
use crate::app;
use core::fmt::Write as _;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::text::Text;

fn small<D>(lcd: &mut D, s: &str, y: i32, color: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    Text::new(s, Point::new(4, y), MonoTextStyle::new(&FONT_6X10, color))
        .draw(lcd)
        .ok();
}

fn field<D>(lcd: &mut D, label: &str, value: &str, y: i32, color: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    small(lcd, label, y, color);
    Text::new(value, Point::new(52, y + 2), MonoTextStyle::new(&FONT_9X18, color))
        .draw(lcd)
        .ok();
}

#[inline(always)]
pub(super) fn draw<D>(lcd: &mut D, app: &mut app::App, snap: &RangeSnapshot)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let (title, active) = page_colors();
    page(lcd, &mut |addr, buf| app.storage_mut().read_raw(addr, buf), 0);
    small(lcd, "CUSTOM RANGE (MHZ)", 12, title);

    for (stage, label, hz, y) in [(0u8, "START", snap.lo, 40), (1u8, "STOP", snap.hi, 66)] {
        let mut value: TextBuf<8> = TextBuf::new();
        if snap.stage == stage && snap.typed_len > 0 {
            value.write_str(snap.typed.as_str()).ok();
        } else {
            super::freq_text(&mut value, hz, 3);
        }
        field(lcd, label, value.as_str(), y, if snap.stage == stage { active } else { t.text });
    }

    let mut step: TextBuf<20> = TextBuf::new();
    step.write_str("STEP ").ok();
    super::num(&mut step, snap.step / 100, 1);
    step.write_str(".").ok();
    super::num(&mut step, snap.step % 100, 2);
    step.write_str(" KHZ UP/DN").ok();
    small(lcd, step.as_str(), 90, t.text);

    if snap.err {
        small(lcd, "BAD RANGE, TRY AGAIN", 106, t.alert);
    }
    small(lcd, "MENU NEXT  EXIT BACK", 120, t.dim);
}
