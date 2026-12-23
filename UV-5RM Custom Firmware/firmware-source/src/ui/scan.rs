use super::list::{fill, title_bar};
use super::standby::{draw_big_freq, panel, text};
use super::{theme, TextBuf, SCREEN_H};
use crate::app;
use core::fmt::Write as _;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;

/// The card, with the same places in it as the home screen's.
const CARD_Y: i32 = 34;
const CARD_H: i32 = 52;
const HEADER_Y: i32 = CARD_Y + 3;
const FREQ_Y: i32 = CARD_Y + 18;

#[derive(Clone, Copy, PartialEq)]
struct Snapshot {
    dir_up: bool,
    channel_mode: bool,
    channel_num: u16,
    freq_hz: u32,
}

pub(crate) struct Cache {
    snap: Option<Snapshot>,
}

impl Cache {
    pub fn new() -> Self {
        Cache { snap: None }
    }
}

pub fn draw_scan<D>(lcd: &mut D, app: &app::App, cache: &mut Cache)
where
    D: DrawTarget<Color = Rgb565>,
{
    let snap = Snapshot {
        dir_up: app.scan_direction_up(),
        channel_mode: app.watching_is_channel_mode(),
        channel_num: app.watching_channel_num(),
        freq_hz: app.watching_freq_hz(),
    };

    match cache.snap {
        None => full_redraw(lcd, app),
        Some(prev) => {
            if (prev.dir_up, prev.channel_mode, prev.channel_num)
                != (snap.dir_up, snap.channel_mode, snap.channel_num)
            {
                draw_header(lcd, app);
            }
            if prev.freq_hz != snap.freq_hz {
                #[cfg(not(feature = "ui-outrun"))]
                fill(lcd, 8, FREQ_Y, 144, 28, theme::t().card);
                #[cfg(feature = "ui-outrun")]
                super::standby::scene(lcd, 8, FREQ_Y, 144, 28);
                draw_big_freq(lcd, snap.freq_hz, FREQ_Y);
            }
        }
    }

    cache.snap = Some(snap);
}

fn full_redraw<D>(lcd: &mut D, app: &app::App)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    super::clear_strip(lcd, 0, SCREEN_H);
    panel(lcd, CARD_Y, CARD_H, 5, t.accent);
    draw_header(lcd, app);
    draw_big_freq(lcd, app.watching_freq_hz(), FREQ_Y);
    text(lcd, "UP/DN STEP  #/EXIT STOP", 8, 114, t.dim);
}

/// What is being scanned and which way, and the channel it is on.
fn draw_header<D>(lcd: &mut D, app: &app::App)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let mut what: TextBuf<16> = TextBuf::new();
    what.write_str(app.chan_mode_name()).ok();
    what.write_str(if app.scan_direction_up() { " UP" } else { " DN" }).ok();
    title_bar(lcd, "SCAN", what.as_str());

    #[cfg(not(feature = "ui-outrun"))]
    fill(lcd, 8, HEADER_Y, 144, 10, t.card);
    #[cfg(feature = "ui-outrun")]
    super::standby::scene(lcd, 8, HEADER_Y, 144, 10);
    if app.watching_is_channel_mode() {
        let mut label: TextBuf<8> = TextBuf::new();
        label.write_str("CH ").ok();
        super::num(&mut label, app.watching_channel_num() as u32 + 1, 3);
        let x = text(lcd, label.as_str(), 8, HEADER_Y, t.accent) + 6;
        text(lcd, app.side_name_str(app.watching_index()), x, HEADER_Y, t.text);
    } else {
        text(lcd, "VFO", 8, HEADER_Y, t.accent);
    }
}
