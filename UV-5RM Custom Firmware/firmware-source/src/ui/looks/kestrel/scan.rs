//! Kestrel scans on its home screen.

use super::standby;
use crate::app;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;

pub(crate) struct Cache(standby::Cache);

impl Cache {
    pub fn new() -> Self {
        Cache(standby::Cache::new())
    }
}

pub fn draw_scan<D>(lcd: &mut D, app: &app::App, cache: &mut Cache)
where
    D: DrawTarget<Color = Rgb565>,
{
    standby::draw(lcd, app, &mut cache.0, true);
}
