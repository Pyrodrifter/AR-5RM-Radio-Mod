//! `../modes.rs` for the older UIs, which draw the range page in `range`.

use super::list::{draw_list, Cache, ListSource};
use super::TextBuf;
use crate::app::{self, modes_table};
use core::fmt::Write as _;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;


struct ModeSource<'a, 'b> {
    current: usize,
    app: &'a mut app::App<'b>,
}

impl<'a, 'b> ListSource for ModeSource<'a, 'b> {
    fn row_count(&mut self) -> usize {
        modes_table().len()
    }

    fn read_flash(&mut self, addr: u32, buf: &mut [u8]) {
        self.app.storage_mut().read_raw(addr, buf);
    }

    fn label(&mut self, index: usize, w: &mut dyn core::fmt::Write) {
        let _ = w.write_str(modes_table()[index].name);
    }

    fn value(&mut self, index: usize, w: &mut dyn core::fmt::Write) -> bool {
        if index == self.current {
            let _ = w.write_str("*");
            true
        } else {
            false
        }
    }
}

pub fn draw_menu<D>(lcd: &mut D, app: &mut app::App, cache: &mut Cache)
where
    D: DrawTarget<Color = Rgb565>,
{
    let index = app.mode_menu_index();
    let mut source = ModeSource {
        current: app.chan_mode_index(),
        app,
    };
    draw_list(lcd, "MODE", &mut source, index, false, cache);
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct RangeSnapshot {
    pub stage: u8,
    pub err: bool,
    pub lo: u32,
    pub hi: u32,
    pub step: u32,
    pub typed: TextBuf<8>,
    pub typed_len: usize,
}

pub struct RangeCache {
    snap: Option<RangeSnapshot>,
}

impl RangeCache {
    pub fn new() -> Self {
        RangeCache { snap: None }
    }
}

pub fn draw_range<D>(lcd: &mut D, app: &mut app::App, cache: &mut RangeCache)
where
    D: DrawTarget<Color = Rgb565>,
{
    let mut typed: TextBuf<8> = TextBuf::new();
    if app.range_input_len() > 0 {
        app.range_input_write(&mut typed);
    }
    let (lo, hi) = app.range_hz();
    let snap = RangeSnapshot {
        stage: app.range_stage(),
        err: app.range_err(),
        lo,
        hi,
        step: app.range_step_deci_hz(),
        typed,
        typed_len: app.range_input_len(),
    };
    if cache.snap == Some(snap) {
        return;
    }
    cache.snap = Some(snap);

    super::range::draw(lcd, app, &snap);
}
