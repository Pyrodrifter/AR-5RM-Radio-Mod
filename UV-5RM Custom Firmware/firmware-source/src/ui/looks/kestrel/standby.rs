//! The home screen of polystirenman's Kestrel firmware (GPL-3.0), with its
//! colours taken from the theme: a card for each side. With dual watch off the
//! other side's place shows the settings of the side you're on.

use super::font::{quiet, text, width, FONT_FREQ};
use super::list::fill;
use super::theme;
use super::{ascii_str, freq_text, icons, num, TextBuf, SCREEN_H, SCREEN_W};
use crate::app::{self, ChannelDisplayMode};
use crate::device::radio::{Modulation, Power, SubAudio};
use crate::ui::fonts::{FONT_6X10, FONT_9X18};
use core::fmt::Write as _;
use embedded_graphics::mono_font::ascii::FONT_5X8;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;

const MARGIN: i32 = 6;
const STATUS_H: i32 = 12;
const CARD_H: i32 = 46;
const CARD_TOP: i32 = STATUS_H + 1;
/// A card's rows: the header, the frequency's baseline, and the chips.
const HEADER_BASE: i32 = 10;
const FREQ_Y: i32 = 13;
const FREQ_BASE: i32 = 28;
const CHIPS_Y: i32 = 31;
/// What the side is doing, at the header's right: seven characters.
const STATE_X: i32 = SCREEN_W - 4 - 7 * 6;

const METER_RULE_Y: i32 = CARD_TOP + 2 * (CARD_H + 1) - 1;
const METER_TOP: i32 = METER_RULE_Y + 2;
const METER_BASE: i32 = METER_TOP + 13;
const SEG_PITCH: i32 = 5;
const S_METER_SEGS: u8 = 13;
const S_METER_X: i32 = SCREEN_W - MARGIN - S_METER_SEGS as i32 * SEG_PITCH + 1;
const MIC_BAR_SEGS: u8 = 18;
const MIC_BAR_X: i32 = MARGIN + 22;

#[derive(Clone, Copy, PartialEq)]
struct Snapshot {
    transmitting: bool,
    /// Power save, dual watch, VOX and key lock.
    flags: [bool; 4],
    seconds: u32,
    master: usize,
    /// How much of a number is typed: DTMF (0 when not dialling), channel, frequency.
    typed: [usize; 3],
    notice: [bool; 2],
    sides: [(u32, Option<u16>); 2],
    chips: [Chips; 2],
    tiles: (u32, u8, bool),
}

/// What a side's chips show.
#[derive(Clone, Copy, PartialEq)]
struct Chips {
    modulation: Modulation,
    power: Power,
    tones: [SubAudio; 2],
    offset_hz: u32,
    dir: u8,
    wide: bool,
    reversed: bool,
}

impl Snapshot {
    fn capture(app: &app::App) -> Self {
        let chips = |i: usize| Chips {
            modulation: app.side_modulation(i),
            power: app.side_power(i),
            tones: [app.side_subaudio_tx(i), app.side_subaudio_rx(i)],
            offset_hz: app.side_offset_hz(i),
            dir: app.side_freq_dir(i),
            wide: app.side_wide_band(i),
            reversed: app.side_reversed(i),
        };
        let side = |i: usize| (shown_hz(app, i), app.side_is_channel_mode(i).then(|| app.side_channel_num(i)));
        Snapshot {
            transmitting: app.is_transmitting(),
            flags: [app.power_save_active(), app.dual_standby_enabled(), app.vox_enabled(), app.is_key_locked()],
            seconds: if app.is_transmitting() { app.tx_elapsed_seconds() } else { 0 },
            master: app.master_index(),
            typed: [
                if app.dtmf_dial_active() { 1 + app.dtmf_dial_len() } else { 0 },
                app.channel_input_len(),
                app.freq_input_len(),
            ],
            notice: [app.tx_prohibited(), app.no_channels_notice()],
            sides: [side(0), side(1)],
            chips: [chips(0), chips(1)],
            tiles: (app.range_step_deci_hz(), app.settings().sql_level, app.settings().tx_forbid),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Idle,
    Heard,
    Tx,
    Scan { up: bool },
    /// S units, or dB over S9.
    Rx { s: u8, over: i32 },
}

#[derive(Clone, Copy, PartialEq)]
struct Meter {
    tx: bool,
    live: bool,
    level: u8,
    dbm: Option<i32>,
    side: Option<usize>,
}

pub(super) struct Cache {
    snap: Option<Snapshot>,
    battery: u8,
    states: [State; 2],
    /// Transmitting, audio open, and the side it is from.
    edges: (bool, bool, usize),
    meter: Option<Meter>,
}

impl Cache {
    pub fn new() -> Self {
        Cache { snap: None, battery: 0, states: [State::Idle; 2], edges: (false, false, 0), meter: None }
    }
}

/// Side `i`'s frequency: the one it is transmitting on, if it is.
fn shown_hz(app: &app::App, i: usize) -> u32 {
    if app.is_transmitting() && i == app.master_index() {
        app.side_tx_freq_hz(i)
    } else {
        app.side_freq_hz(i)
    }
}

pub fn draw_standby<D>(lcd: &mut D, app: &app::App, cache: &mut Cache)
where
    D: DrawTarget<Color = Rgb565>,
{
    draw(lcd, app, cache, false);
}

#[inline(never)]
pub(super) fn draw<D>(lcd: &mut D, app: &app::App, cache: &mut Cache, scanning: bool)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let snap = Snapshot::capture(app);
    let noticed = snap.notice != [false; 2];
    // Other sides, tiles in one's place and notices repaint everything.
    let dual = snap.flags[1];
    let prev = cache.snap.filter(|p| (p.master, p.flags[1], p.notice) == (snap.master, dual, snap.notice));
    let fresh = prev.is_none();
    if fresh {
        fill(lcd, 0, 0, SCREEN_W, SCREEN_H, t.bg);
        fill(lcd, 0, STATUS_H, SCREEN_W, 1, t.accent);
        fill(lcd, MARGIN, METER_RULE_Y, SCREEN_W - 2 * MARGIN, 1, t.line);
    }
    if fresh || !noticed {
        let status = |p: &Snapshot| (p.flags, p.transmitting, p.seconds, p.sides[p.master].1.is_some());
        if prev.as_ref().map(status) != Some(status(&snap)) {
            draw_status(lcd, app, &snap, scanning);
        }
        let edges = (snap.transmitting, app.audio_open(), app.watching_index());
        for i in 0..2 {
            let top = CARD_TOP + i as i32 * (CARD_H + 1);
            if !dual && i != snap.master {
                let tiles = |p: &Snapshot| (p.tiles, p.chips[p.master]);
                if prev.as_ref().map(tiles) != Some(tiles(&snap)) {
                    draw_tiles(lcd, app, top);
                }
                continue;
            }
            let bg = if i == snap.master { t.card } else { t.bg };
            if fresh {
                fill(lcd, 0, top, SCREEN_W, CARD_H, bg);
            }
            let head = |p: &Snapshot| (p.sides[i], p.typed, p.transmitting);
            if prev.as_ref().map(head) != Some(head(&snap)) {
                draw_header(lcd, app, i, top, bg);
                draw_freq_row(lcd, app, i, top, bg);
            }
            if prev.map(|p| p.chips[i]) != Some(snap.chips[i]) {
                draw_chips(lcd, &snap.chips[i], i == snap.master, top + CHIPS_Y, bg);
            }
            let state = state(app, i, scanning);
            if fresh || cache.states[i] != state {
                cache.states[i] = state;
                draw_state(lcd, state, top, bg);
            }
            if fresh || cache.edges != edges {
                let edge = if snap.transmitting {
                    if i == snap.master { t.alert } else { t.line }
                } else if edges.1 && i == edges.2 {
                    t.ok
                } else if i == snap.master {
                    t.accent
                } else {
                    t.line
                };
                card(lcd, 0, top, SCREEN_W, CARD_H, edge, t.bg);
            }
        }
        cache.edges = edges;
        cache.snap = Some(snap);
        if noticed {
            let (label, color) = if snap.notice[0] { ("TX prohibited", t.alert) } else { ("No channels", t.warn) };
            let w = width(label, &FONT_6X10) + 16;
            let (x, y) = ((SCREEN_W - w) / 2, SCREEN_H / 2 - 11);
            fill(lcd, x, y, w, 22, t.bg);
            icons::draw_outline(lcd, Point::new(x, y), Size::new(w as u32, 22), color);
            text(lcd, label, &FONT_6X10, x + 8, y + 13, color, None);
        }
    }

    let bars = app.battery_bars();
    if fresh || cache.battery != bars {
        cache.battery = bars;
        let x = SCREEN_W - MARGIN - icons::BATTERY_W;
        fill(lcd, x, 0, icons::BATTERY_W, STATUS_H, t.bg);
        let color = match bars {
            0 | 1 => t.alert,
            2 => t.warn,
            _ => t.ok,
        };
        icons::draw_battery(lcd, x, 1, bars, t.dim, color);
    }
    draw_meter(lcd, app, &mut cache.meter, fresh);
}

/// A box's edge, with its corners in `outside` to round them.
#[inline(never)]
pub(super) fn card<D>(lcd: &mut D, x: i32, y: i32, w: i32, h: i32, edge: Rgb565, outside: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    icons::draw_outline(lcd, Point::new(x, y), Size::new(w as u32, h as u32), edge);
    for (x, y) in [(x, y), (x + w - 1, y), (x, y + h - 1), (x + w - 1, y + h - 1)] {
        fill(lcd, x, y, 1, 1, outside);
    }
}

/// What the keys act on (or how long you've been transmitting), the flags that
/// fit, and the channel group.
fn draw_status<D>(lcd: &mut D, app: &app::App, snap: &Snapshot, scanning: bool)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    const END: i32 = 125;
    const BASE: i32 = 8;
    fill(lcd, 0, 0, END, STATUS_H, t.bg);
    let [saving, dual, vox, locked] = snap.flags;
    let mut x = if snap.transmitting {
        let mut time: TextBuf<8> = TextBuf::new();
        num(&mut time, snap.seconds / 60, 2);
        time.write_str(":").ok();
        num(&mut time, snap.seconds % 60, 2);
        text(lcd, time.as_str(), &FONT_6X10, 4, BASE + 1, t.alert, None)
    } else {
        let name = if scanning { "Scan " } else if snap.sides[snap.master].1.is_some() { "CH " } else { "VFO " };
        let x = text(lcd, name, &FONT_5X8, 3, BASE, t.text, None);
        let (side, color) = if snap.master == 0 { ("A", t.accent) } else { ("B", t.warn) };
        text(lcd, side, &FONT_5X8, x, BASE, color, None)
    } + 6;
    let mode = app.chan_mode_short();
    let mode_x = END - 2 - width(mode, &FONT_5X8);
    text(lcd, mode, &FONT_5X8, mode_x, BASE, t.accent, None);
    if locked {
        icons::draw_padlock(lcd, x, 1, t.warn);
        x += 12;
    }
    for (on, label, color) in [
        (vox, "VOX", t.warn),
        (dual && !snap.transmitting, "DWR", t.accent),
        (saving && !snap.transmitting, "PS", t.dim),
    ] {
        if on && x + width(label, &FONT_5X8) <= mode_x - 3 {
            x = text(lcd, label, &FONT_5X8, x, BASE, color, None) + 5;
        }
    }
}

// the settings of the side you're on

#[inline(never)]
fn draw_tiles<D>(lcd: &mut D, app: &app::App, top: i32)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let side = app.master_index();
    let settings = app.settings();
    let mut step: TextBuf<8> = TextBuf::new();
    put_step(&mut step, app.range_step_deci_hz());
    let mut squelch: TextBuf<8> = TextBuf::new();
    num(&mut squelch, settings.sql_level as u32, 1);
    let locked = settings.tx_forbid;
    let power = match app.side_power(side) {
        Power::Low => ("LOW", t.ok),
        Power::Mid => ("MID", t.warn),
        Power::High => ("HIGH", t.alert),
    };
    for (n, (label, value, color)) in [
        ("Mode", mod_label(app.side_modulation(side)), t.accent),
        ("BW", if app.side_wide_band(side) { "Wide" } else { "Nar" }, t.text),
        ("Power", power.0, power.1),
        ("Step", step.as_str(), t.text),
        ("Squelch", squelch.as_str(), t.text),
        ("TX lock", if locked { "On" } else { "Off" }, if locked { t.warn } else { t.dim }),
    ]
    .into_iter()
    .enumerate()
    {
        let (x, y) = (2 + n as i32 % 3 * 53, top + 1 + n as i32 / 3 * 23);
        fill(lcd, x, y, 51, 21, t.card);
        card(lcd, x, y, 51, 21, t.line, t.bg);
        text(lcd, label, &FONT_5X8, x + 4, y + 7, t.dim, None);
        text(lcd, value, &FONT_9X18, x + 4, y + 18, color, None);
        if n == 4 {
            // A rising bar beside the squelch level.
            for k in 0..9 {
                let h = k / 2 + 2;
                let color = if k < settings.sql_level as i32 { t.ok } else { t.line };
                fill(lcd, x + 14 + k * 4, y + 18 - h, 3, h, color);
            }
        }
    }
}

/// A step in 10 Hz: "25k", "12.5k", "6.25k".
pub(super) fn put_step(w: &mut dyn core::fmt::Write, step: u32) {
    put_hundredths(w, step);
    w.write_str("k").ok();
}

/// `v` hundredths, without zeros at the end.
#[inline(never)]
fn put_hundredths(w: &mut dyn core::fmt::Write, v: u32) {
    num(w, v / 100, 1);
    let (rest, width) = if v % 10 != 0 { (v % 100, 2) } else { (v % 100 / 10, 1) };
    if rest != 0 {
        w.write_str(".").ok();
        num(w, rest, width);
    }
}

// the cards

/// The channel name, where the display mode shows it in the frequency's place.
fn big_name<'a>(app: &'a app::App, i: usize) -> &'a str {
    if app.channel_display_mode() != ChannelDisplayMode::Frequency && app.side_is_channel_mode(i) {
        app.side_name_str(i)
    } else {
        ""
    }
}

/// Bands by frequency in 100 kHz.
static BANDS: [(u32, u32, &str); 7] = [
    (500, 540, "6m"),
    (875, 1080, "FM"),
    (1080, 1370, "AIR"),
    (1440, 1480, "2m"),
    (4460, 4462, "PMR"),
    (4300, 4500, "70cm"),
    (0, 3000, "VHF"),
];

/// The side in a square, then "VFO · 2m", or a channel's number and its name
/// or band.
fn draw_header<D>(lcd: &mut D, app: &app::App, i: usize, top: i32, bg: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    fill(lcd, 1, top + 1, STATE_X - 1, FREQ_Y - 1, bg);
    let master = i == app.master_index();
    let letter = if i == 0 { "A" } else { "B" };
    let y = top + 2;
    let edge = if !master {
        t.dim
    } else if app.is_transmitting() {
        t.alert
    } else if i == 0 {
        t.accent
    } else {
        t.warn
    };
    if master {
        fill(lcd, 3, y, 10, 10, edge);
    }
    card(lcd, 3, y, 10, 10, edge, bg);
    text(lcd, letter, &FONT_5X8, 6, y + 8, if master { t.bg } else { t.dim }, None);

    let base = top + HEADER_BASE;
    let color = if master { t.text } else { quiet() };
    let mut number: TextBuf<8> = TextBuf::new();
    let typed = if master { app.channel_input_len().min(3) } else { 0 };
    if typed > 0 {
        number.write_str("M").ok();
        for at in 0..3 {
            if at + typed < 3 {
                number.write_str("-").ok();
            } else {
                num(&mut number, app.freq_input_digit(at + typed - 3) as u32, 1);
            }
        }
        text(lcd, number.as_str(), &FONT_6X10, 17, base, t.warn, None);
        return;
    }
    let channel = app.side_is_channel_mode(i);
    if channel {
        num(&mut number, app.side_channel_num(i) as u32 + 1, 3);
    } else {
        number.write_str("VFO").ok();
    }
    let x = text(lcd, number.as_str(), &FONT_6X10, 17, base, color, None);
    fill(lcd, x + 2, base - 4, 2, 2, t.dim);
    if channel && big_name(app, i).is_empty() {
        text(lcd, app.side_name_str(i), &FONT_6X10, x + 6, base, color, None);
    } else {
        let f = app.side_freq_hz(i) / 100_000;
        let band = BANDS.iter().find(|b| (b.0..b.1).contains(&f)).map_or("UHF", |b| b.2);
        text(lcd, band, &FONT_6X10, x + 6, base, if master { quiet() } else { t.dim }, None);
    }
}

fn state(app: &app::App, i: usize, scanning: bool) -> State {
    let master = i == app.master_index();
    if app.is_transmitting() && master {
        State::Tx
    } else if !app.is_transmitting() && i == app.watching_index() && (app.is_monitor() || app.rssi_open()) {
        State::Rx { s: app.s_meter_s_number(), over: app.s_meter_over_s9_dbm() }
    } else if scanning && master {
        State::Scan { up: app.scan_direction_up() }
    } else if app.last_signal_side() == Some(i) {
        State::Heard
    } else {
        State::Idle
    }
}

fn draw_state<D>(lcd: &mut D, state: State, top: i32, bg: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let mut label: TextBuf<8> = TextBuf::new();
    let color = match state {
        State::Rx { s, over } => {
            label.write_str(if over > 0 { "S9+" } else { "S" }).ok();
            num(&mut label, if over > 0 { over as u32 } else { s as u32 }, 1);
            t.ok
        }
        _ => {
            let (word, color) = match state {
                State::Tx => ("TX", t.alert),
                State::Scan { up: true } => ("scan up", t.accent),
                State::Scan { up: false } => ("scan dn", t.accent),
                State::Heard => ("heard", t.dim),
                _ => ("idle", t.dim),
            };
            label.write_str(word).ok();
            color
        }
    };
    // In filled cells: this changes with the signal.
    let x = SCREEN_W - 4 - width(label.as_str(), &FONT_6X10);
    fill(lcd, STATE_X, top + 3, x - STATE_X, 10, bg);
    text(lcd, label.as_str(), &FONT_6X10, x, top + HEADER_BASE, color, Some(bg));
}

/// The frequency, the name, or what is being typed.
fn draw_freq_row<D>(lcd: &mut D, app: &app::App, i: usize, top: i32, bg: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    fill(lcd, 1, top + FREQ_Y, SCREEN_W - 2, CHIPS_Y - FREQ_Y, bg);
    let master = i == app.master_index();
    let base = top + FREQ_BASE;
    let color = if master { t.text } else { quiet() };
    let hz = shown_hz(app, i);
    let mut line: TextBuf<20> = TextBuf::new();
    let name = big_name(app, i);
    if master && app.freq_input_len() > 0 {
        for at in 0..6 {
            line.write_str(if at == 3 { "." } else { "" }).ok();
            if at < app.freq_input_len() {
                num(&mut line, app.freq_input_digit(at) as u32, 1);
            } else {
                line.write_str("-").ok();
            }
        }
        text(lcd, line.as_str(), &FONT_FREQ, SCREEN_W - MARGIN - 7 * 9, base, t.warn, None);
    } else if master && app.dtmf_dial_active() {
        line.write_str(">").ok();
        for at in 0..app.dtmf_dial_capacity() {
            let digit = if at < app.dtmf_dial_len() { app.dtmf_dial_digit(at).min(16) } else { 17 };
            line.write_str(ascii_str(&[b"0123456789ABCD*#?-"[digit as usize]])).ok();
        }
        text(lcd, line.as_str(), &FONT_6X10, MARGIN, base - 3, t.warn, None);
    } else if !name.is_empty() {
        let both = app.channel_display_mode() == ChannelDisplayMode::NameFreq;
        let font = if both && name.len() > 11 { &FONT_6X10 } else { &FONT_9X18 };
        text(lcd, name, font, SCREEN_W - MARGIN - width(name, font), base - 1, color, None);
        if both {
            freq_text(&mut line, hz, 3);
            text(lcd, line.as_str(), &FONT_6X10, MARGIN, base - 1, t.dim, None);
        }
    } else {
        // The last two digits small.
        freq_text(&mut line, hz, 3);
        let mut tail: TextBuf<8> = TextBuf::new();
        num(&mut tail, hz / 10 % 100, 2);
        let x = SCREEN_W - MARGIN - 2 * 6;
        text(lcd, line.as_str(), &FONT_FREQ, x - 1 - width(line.as_str(), &FONT_FREQ), base, color, None);
        text(lcd, tail.as_str(), &FONT_6X10, x, base, t.dim, None);
    }
}

fn mod_label(modulation: Modulation) -> &'static str {
    match modulation {
        Modulation::Fm => "FM",
        Modulation::Am => "AM",
        Modulation::Usb => "USB",
        Modulation::Cw => "CW",
        Modulation::Cwf => "CWF",
    }
}

/// "T88.5" (sent), "TS88.5" (both ways), "R88.5" (received), "D023N" (DCS both
/// ways), or "Cross".
fn put_tones(w: &mut dyn core::fmt::Write, [tx, rx]: [SubAudio; 2]) {
    let (prefix, tone) = match (tx, rx) {
        (SubAudio::None, SubAudio::None) => return,
        (_, SubAudio::None) => ("T", tx),
        (SubAudio::None, _) => ("R", rx),
        (SubAudio::Ctcss(_), _) if tx == rx => ("TS", tx),
        _ if tx == rx => ("", tx),
        _ => ("Cross", SubAudio::None),
    };
    w.write_str(prefix).ok();
    match tone {
        SubAudio::None => {}
        SubAudio::Ctcss(v) => {
            num(w, v as u32 / 10, 1);
            w.write_str(".").ok();
            num(w, v as u32 % 10, 1);
        }
        SubAudio::Dcs { code, inverted } => {
            w.write_str("D").ok();
            for shift in [6, 3, 0] {
                num(w, code as u32 >> shift & 7, 1);
            }
            w.write_str(if inverted { "I" } else { "N" }).ok();
        }
    }
}

/// Mode, width, power, tone, repeater shift and reverse, as many as fit.
fn draw_chips<D>(lcd: &mut D, chips: &Chips, master: bool, y: i32, bg: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    fill(lcd, 1, y, SCREEN_W - 2, 12, bg);
    let mut tone: TextBuf<8> = TextBuf::new();
    put_tones(&mut tone, chips.tones);
    let mut shift: TextBuf<8> = TextBuf::new();
    if chips.offset_hz != 0 && matches!(chips.dir, 1 | 2) {
        shift.write_str(if chips.dir == 1 { "+" } else { "-" }).ok();
        if chips.offset_hz >= 1_000_000 {
            put_hundredths(&mut shift, chips.offset_hz / 10_000);
            shift.write_str("M").ok();
        } else {
            num(&mut shift, chips.offset_hz / 1000, 1);
            shift.write_str("k").ok();
        }
    }
    let power = match chips.power {
        Power::Low => "LOW",
        Power::Mid => "MID",
        Power::High => "HIGH",
    };
    let (edge, color) = if master { (t.dim, t.text) } else { (t.line, t.dim) };
    let mut x = 3;
    for label in [
        mod_label(chips.modulation),
        if chips.wide { "WIDE" } else { "NAR" },
        power,
        tone.as_str(),
        shift.as_str(),
        if chips.reversed { "Rev" } else { "" },
    ] {
        let w = width(label, &FONT_6X10) + 4;
        if !label.is_empty() && x + w <= SCREEN_W - 3 {
            card(lcd, x, y, w, 11, edge, bg);
            text(lcd, label, &FONT_6X10, x + 2, y + 8, color, None);
            x += w + 2;
        }
    }
}

// the meter

fn meter(app: &app::App) -> Meter {
    if app.is_transmitting() {
        let level = (app.mic_level() as u32 * MIC_BAR_SEGS as u32 + 127) / 255;
        return Meter { tx: true, live: true, level: level as u8, dbm: None, side: None };
    }
    let dual = app.dual_standby_enabled();
    let (live, heard) = if app.audio_open() {
        (true, Some((app.watching_index(), app.rssi_dbm())))
    } else {
        (false, app.last_signal_peak())
    };
    Meter {
        tx: false,
        live,
        level: if live { app.s_meter_level() } else { heard.map_or(0, |h| app::s_meter_level_of(h.1)) },
        dbm: heard.map(|h| h.1),
        side: heard.filter(|_| dual).map(|h| h.0),
    }
}

fn draw_meter<D>(lcd: &mut D, app: &app::App, last: &mut Option<Meter>, fresh: bool)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let meter = meter(app);
    let prev = last.filter(|_| !fresh);
    if prev == Some(meter) {
        return;
    }
    *last = Some(meter);
    let moved = prev.map(|p| p.tx) != Some(meter.tx);
    if moved {
        fill(lcd, 0, METER_TOP, SCREEN_W, SCREEN_H - METER_TOP, t.bg);
        if !meter.tx {
            // Two letters are as wide as two segments.
            text(lcd, "1 3 5 7 9 +20", &FONT_5X8, S_METER_X, SCREEN_H - 1, t.dim, None);
        }
    }

    // Padded to the bar, over the old text.
    let mut line: TextBuf<16> = TextBuf::new();
    if meter.tx {
        line.write_str("MIC").ok();
    } else {
        line.write_str(if meter.live { "" } else { "Last " }).ok();
        line.write_str(["", "A ", "B "][meter.side.map_or(0, |i| 1 + (i & 1))]).ok();
        if let Some(dbm) = meter.dbm {
            line.write_str(if dbm < 0 { "-" } else { "" }).ok();
            num(&mut line, dbm.unsigned_abs(), 1);
            line.write_str("dBm").ok();
            if meter.live {
                let over = app.s_meter_over_s9_dbm();
                line.write_str(if over > 0 { " +" } else { " S" }).ok();
                num(&mut line, if over > 0 { over as u32 } else { app.s_meter_s_number() as u32 }, 1);
            }
        } else {
            line.write_str("--").ok();
        }
        line.write_str("                ").ok();
    }
    let color = match meter {
        Meter { tx: true, .. } => t.alert,
        Meter { live: true, .. } => t.text,
        _ => t.dim,
    };
    if moved || !meter.tx {
        text(lcd, line.as_str(), &FONT_5X8, MARGIN, METER_TOP + 9, color, Some(t.bg));
    }

    let (x, segs) = if meter.tx { (MIC_BAR_X, MIC_BAR_SEGS) } else { (S_METER_X, S_METER_SEGS) };
    if !moved && prev.map(|p| (p.level, p.live)) == Some((meter.level, meter.live)) {
        return;
    }
    for i in 0..segs {
        // Live, everything up to the level; the last signal heard is one mark.
        let on = if meter.live { i < meter.level } else { i + 1 == meter.level };
        let color = match i {
            _ if !on => t.line,
            _ if meter.tx => t.alert,
            0..=8 => t.ok,
            9..=11 => t.warn,
            _ => t.alert,
        };
        let h = (i as i32 + 1).min(10);
        fill(lcd, x + i as i32 * SEG_PITCH, METER_BASE - h, SEG_PITCH - 1, h, color);
    }
}
