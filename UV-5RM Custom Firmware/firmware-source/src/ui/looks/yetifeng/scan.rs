//! The scan page of bryceroyal's Yetifeng5RM firmware (GPL-3.0).

use super::font::text;
use super::list::{draw_title, fill};
use super::standby::{draw_freq, draw_meter, meter_rule, mod_label, put_tone, Meter};
use super::{num, theme, TextBuf, SCREEN_H, SCREEN_W};
use crate::app;
use crate::device::radio::SubAudio;
use core::fmt::Write as _;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;

const RH: i32 = 8;

#[derive(Clone, Copy, PartialEq)]
struct Snapshot {
    up: bool,
    channel: Option<u16>,
    freq_hz: u32,
}

pub(crate) struct Cache {
    snap: Option<Snapshot>,
    meter: Option<Meter>,
}

impl Cache {
    pub fn new() -> Self {
        Cache { snap: None, meter: None }
    }
}

pub fn draw_scan<D>(lcd: &mut D, app: &app::App, cache: &mut Cache)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let snap = Snapshot {
        up: app.scan_direction_up(),
        channel: app.watching_is_channel_mode().then(|| app.watching_channel_num()),
        freq_hz: app.watching_freq_hz(),
    };
    let fresh = cache.snap.is_none();
    if fresh {
        fill(lcd, 0, 0, SCREEN_W, SCREEN_H, t.bg);
        draw_title(lcd, "SCAN");
        text(lcd, app.chan_mode_name(), 0, 2 * RH, 1, t.dim, t.bg);
        text(lcd, "UP/DN STEP  #/EXIT STOP", 0, 11 * RH, 1, t.dim, t.bg);
        meter_rule(lcd);
    }
    if cache.snap != Some(snap) {
        // Everything is drawn over the last channel, so nothing blinks.
        text(lcd, if snap.up { "UP" } else { "DN" }, SCREEN_W - 10, 4, 1, t.text, t.bg);
        let side = app.watching_index();
        let mut number: TextBuf<8> = TextBuf::new();
        number.write_str(if snap.channel.is_some() { "CH " } else { "   VFO" }).ok();
        if let Some(channel) = snap.channel {
            num(&mut number, channel as u32 + 1, 3);
        }
        text(lcd, number.as_str(), SCREEN_W - 30, 2 * RH, 1, t.text, t.bg);
        let mode = Some(mod_label(app.side_modulation(side)));
        if snap.channel.is_some() {
            let mut name: TextBuf<16> = TextBuf::new();
            name.write_str(app.side_name_str(side)).ok();
            name.write_str("                ").ok();
            text(lcd, name.as_str(), 0, 4 * RH, 2, t.accent, t.bg);
            draw_freq(lcd, snap.freq_hz, 7 * RH, false, mode, t.text);
        } else {
            draw_freq(lcd, snap.freq_hz, 4 * RH, true, mode, t.accent);
        }
        let tone = match app.side_subaudio_rx(side) {
            SubAudio::None => app.side_subaudio_tx(side),
            tone => tone,
        };
        let mut line: TextBuf<16> = TextBuf::new();
        line.write_str(match tone {
            SubAudio::None => "",
            SubAudio::Ctcss(_) => "PL ",
            SubAudio::Dcs { .. } => "DCS ",
        })
        .ok();
        put_tone(&mut line, tone);
        line.write_str("                ").ok();
        text(lcd, line.as_str(), 0, 9 * RH, 1, t.text, t.bg);
        cache.snap = Some(snap);
    }
    draw_meter(lcd, app, &mut cache.meter, fresh);
}
