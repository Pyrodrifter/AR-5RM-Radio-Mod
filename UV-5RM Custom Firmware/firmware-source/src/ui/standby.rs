//! Home screen with a status bar, a framed readout for the active side
//! and a compact standby panel. With dual watch on, both sides get the
//! large readout. The active side's card has brackets in the theme's colour.
//! There, labels and the frequency are `accent` and names `text`; the other card
//! is all `dim`. Only what changed is redrawn.

use super::backdrop;
use super::list::fill;
use super::theme::{self, Theme};
use super::{freq_text, icons, num, TextBuf, SCREEN_H, SCREEN_W};
use crate::app::{self, ChannelDisplayMode};
use crate::device::radio::{Modulation, Power, SubAudio};
use core::convert::Infallible;
use core::fmt::Write as _;
use embedded_graphics::mono_font::{MonoFont, MonoTextStyle};
use crate::ui::fonts::FONT_6X10;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::text::{Baseline, Text};

// The grid. Everything stands between two margins, 8 pixels in from the
// screen's edges, and rows of text, bars and symbols are all 7 pixels tall, so
// what shares a row shares its top and baseline. Cards start 2 pixels in, and
// their brackets end where the left margin begins.
const PANEL_X: i32 = 2;
const PANEL_W: i32 = SCREEN_W - 2 * PANEL_X;
const LEFT: i32 = 8;
/// Where right-aligned text ends. A letter's last column is blank, so its ink
/// stops at 151, as far from the edge as the left margin.
const RIGHT: i32 = 153;
const SMALL_W: i32 = 6;
const STATUS_H: i32 = 14;
const BATTERY_X: i32 = RIGHT - 1 - icons::BATTERY_W;
const BATTERY_DIVIDER: i32 = 98;
/// Between two items on a row.
const GAP: i32 = 6;

const CARD_Y: i32 = 16;
const SINGLE_H: i32 = 93;
const STBY_Y: i32 = 111;
/// Text top of the numbers under the single layout's meter.
const SCALE_Y: i32 = CARD_Y + 80;
/// Two of these, 2 pixels apart, with dual watch on.
const DUAL_H: i32 = 54;
/// The RX/TX marker at the right end of a header.
const RX_X: i32 = RIGHT - 2 * SMALL_W;
/// The dual layout's symbols, so that the bandwidth ends on the margin.
const TAGS_X: i32 = 109;
/// Room for `-121dBm`.
const READING_X: i32 = RIGHT - 7 * SMALL_W;

const SIDES: [&str; 2] = ["A", "B"];

static mut BG_PRESENT: bool = false;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Snapshot {
    is_transmitting: bool,
    power_save: bool,
    dual_standby: bool,
    vox: bool,
    key_locked: bool,
    master_index: usize,
    dtmf_dial_active: bool,
    dtmf_dial_len: usize,
    channel_input_len: usize,
    freq_input_len: usize,
    tx_prohibited: bool,
    no_channels_notice: bool,
    sides: [SideSnapshot; 2],
}

pub(super) struct Cache {
    structural: Option<Snapshot>,
    battery: Option<(u8, u16)>,
    rx_status: [Option<RxStatusText>; 2],
    tx_elapsed: Option<u32>,
    meter: Option<MeterState>,
}

impl Cache {
    pub fn new() -> Self {
        Cache {
            structural: None,
            battery: None,
            rx_status: [None, None],
            tx_elapsed: None,
            meter: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum RxStatusText {
    None,
    Rx,
    Tx,
    LastSignal,
}

#[derive(Clone, Copy, PartialEq)]
struct MeterState {
    tx: bool,
    level: u8,
    live: bool,
    /// The signal, or the last one's peak; none before the first or in TX.
    dbm: Option<i32>,
    side: u8,
}

#[derive(Clone, Copy, PartialEq)]
struct SideSnapshot {
    freq_hz: u32,
    is_channel_mode: bool,
    channel_num: u16,
    modulation: Modulation,
    power: Power,
    subaudio_tx: SubAudio,
    subaudio_rx: SubAudio,
    offset_hz: u32,
    freq_dir: u8,
    wide_band: bool,
    reversed: bool,
}

impl Snapshot {
    fn overlay_active(&self) -> bool {
        self.tx_prohibited || self.no_channels_notice
    }

    fn flags(&self) -> (bool, bool, bool, bool) {
        (self.is_transmitting, self.power_save, self.vox, self.key_locked)
    }

    fn capture(app: &app::App) -> Self {
        let side = |i: usize| -> SideSnapshot {
            SideSnapshot {
                freq_hz: shown_freq(app, i),
                is_channel_mode: app.side_is_channel_mode(i),
                channel_num: app.side_channel_num(i),
                modulation: app.side_modulation(i),
                power: app.side_power(i),
                subaudio_tx: app.side_subaudio_tx(i),
                subaudio_rx: app.side_subaudio_rx(i),
                offset_hz: app.side_offset_hz(i),
                freq_dir: app.side_freq_dir(i),
                wide_band: app.side_wide_band(i),
                reversed: app.side_reversed(i),
            }
        };
        Snapshot {
            is_transmitting: app.is_transmitting(),
            power_save: app.power_save_active(),
            dual_standby: app.dual_standby_enabled(),
            vox: app.vox_enabled(),
            key_locked: app.is_key_locked(),
            master_index: app.master_index(),
            dtmf_dial_active: app.dtmf_dial_active(),
            dtmf_dial_len: app.dtmf_dial_len(),
            channel_input_len: app.channel_input_len(),
            freq_input_len: app.freq_input_len(),
            tx_prohibited: app.tx_prohibited(),
            no_channels_notice: app.no_channels_notice(),
            sides: [side(0), side(1)],
        }
    }
}

/// In channel (MR) mode a named channel shows its name large and its
/// frequency small, unless the display mode asks for the frequency.
fn name_big(app: &app::App, i: usize) -> bool {
    app.side_is_channel_mode(i)
        && !app.side_name_str(i).is_empty()
        && app.channel_display_mode() != ChannelDisplayMode::Frequency
}

/// The frequency a side shows: its TX frequency while transmitting on it.
fn shown_freq(app: &app::App, i: usize) -> u32 {
    if app.is_transmitting() && i == app.master_index() {
        app.side_tx_freq_hz(i)
    } else {
        app.side_freq_hz(i)
    }
}

// ---- drawing primitives ----

/// Clears a rectangle to the background (or the uploaded picture), dimmed
/// more under a `readout`.
#[inline(never)]
fn paint_backdrop<D>(lcd: &mut D, app: &mut app::App, y: i32, h: i32, readout: bool)
where
    D: DrawTarget<Color = Rgb565>,
{
    let inset = if readout { PANEL_X + 1 } else { 0 };
    backdrop::paint_background(
        lcd,
        &mut |a, b| app.storage_mut().read_raw(a, b),
        unsafe { BG_PRESENT },
        inset,
        y,
        SCREEN_W - 2 * inset,
        h,
        readout,
        theme::t().bg,
    );
}

#[inline(never)]
pub(super) fn panel<D>(lcd: &mut D, y: i32, h: i32, len: i32, color: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    fill(lcd, PANEL_X, y, PANEL_W, h, theme::t().card);
    icons::draw_brackets(lcd, PANEL_X, y, PANEL_W, h, len, color);
}

/// Text with its top at `y`; returns the x after it.
#[inline(never)]
pub(super) fn text<D>(lcd: &mut D, s: &str, x: i32, y: i32, color: Rgb565) -> i32
where
    D: DrawTarget<Color = Rgb565>,
{
    Text::with_baseline(s, Point::new(x, y), MonoTextStyle::new(&FONT_6X10, color), Baseline::Top)
        .draw(lcd)
        .ok();
    x + s.len() as i32 * SMALL_W
}

fn text_right<D>(lcd: &mut D, s: &str, right: i32, y: i32, color: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    text(lcd, s, right - s.len() as i32 * SMALL_W, y, color);
}

/// Draws the channel name three times taller, with a width that fits the readout.
struct Scaled<'a, D> {
    lcd: &'a mut D,
    x: i32,
    y: i32,
    scale_x: i32,
}

impl<D> OriginDimensions for Scaled<'_, D> {
    fn size(&self) -> Size {
        Size::new(SCREEN_W as u32, SCREEN_H as u32)
    }
}

impl<D> DrawTarget for Scaled<'_, D>
where
    D: DrawTarget<Color = Rgb565>,
{
    type Color = Rgb565;
    type Error = Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Infallible>
    where
        I: IntoIterator<Item = Pixel<Rgb565>>,
    {
        for Pixel(p, c) in pixels {
            fill(self.lcd, self.x + p.x * self.scale_x, self.y + p.y * 3, self.scale_x, 3, c);
        }
        Ok(())
    }
}

/// Large digits, 18x28: a 5x7 dot font whose rows are 4 pixels tall and
/// whose columns are 4, 3, 4, 3 and 4 wide (upright strokes stand in the wide
/// ones), with a dash (index 10) for digits still to be typed.
const DIGITS: [[u8; 7]; 11] = [
    [14, 17, 17, 17, 17, 17, 14],
    [4, 12, 4, 4, 4, 4, 14],
    [14, 17, 1, 2, 4, 8, 31],
    [30, 1, 1, 14, 1, 1, 30],
    [17, 17, 17, 31, 1, 1, 1],
    [31, 16, 16, 30, 1, 1, 30],
    [14, 16, 16, 30, 17, 17, 14],
    [31, 1, 2, 4, 4, 4, 4],
    [14, 17, 17, 14, 17, 17, 14],
    [14, 17, 17, 15, 1, 1, 14],
    [0, 0, 0, 31, 0, 0, 0],
];

/// `MMM.kkk` in the large digits with the last two small after it, from
/// margin to margin. With `typed`, the frequency being keyed in, on the same
/// places with dashes for what is still missing.
fn big_freq<D>(lcd: &mut D, hz: u32, y: i32, color: Rgb565, typed: Option<&app::App>)
where
    D: DrawTarget<Color = Rgb565>,
{
    let mut x = LEFT;
    let mut place = 100_000_000;
    for pos in 0..6 {
        let digit = hz / place % 10;
        place /= 10;
        let glyph = match typed {
            Some(app) if pos < app.freq_input_len() => app.freq_input_digit(pos) as usize,
            Some(_) => 10,
            None if pos == 0 && digit == 0 => 11,
            None => digit as usize,
        };
        if let Some(rows) = DIGITS.get(glyph) {
            for (r, &bits) in rows.iter().enumerate() {
                for col in 0..5 {
                    if bits & (16 >> col) != 0 {
                        fill(lcd, x + (col * 7 + 1) / 2, y + r as i32 * 4, 4 - (col & 1), 4, color);
                    }
                }
            }
        }
        x += 21;
        if pos == 2 {
            fill(lcd, x, y + 24, 4, 4, color);
            x += 7;
        }
    }
    if typed.is_none() {
        let mut tail: TextBuf<4> = TextBuf::new();
        num(&mut tail, hz / 10 % 100, 2);
        text(lcd, tail.as_str(), x, y + 20, theme::t().dim);
    }
}

// ---- layout ----

/// Whether side `i` gets a card with a large readout: both with dual watch,
/// else only the master.
fn has_box(snap: &Snapshot, i: usize) -> bool {
    snap.dual_standby || i == snap.master_index
}

/// Top of side `i`'s card.
fn card_y(snap: &Snapshot, i: usize) -> i32 {
    CARD_Y + if snap.dual_standby { i as i32 * (DUAL_H + 2) } else { 0 }
}

/// Text top of side `i`'s header.
fn header_y(snap: &Snapshot, i: usize) -> i32 {
    card_y(snap, i) + 2
}

/// Text top of the row with the meter.
fn meter_y(snap: &Snapshot, i: usize) -> i32 {
    card_y(snap, i) + if snap.dual_standby { 43 } else { 70 }
}

fn full_redraw<D>(lcd: &mut D, app: &mut app::App, snap: &Snapshot)
where
    D: DrawTarget<Color = Rgb565>,
{
    unsafe {
        BG_PRESENT = backdrop::background_present(&mut |a, b| app.storage_mut().read_raw(a, b));
    }
    let t = theme::t();
    // Only around the strip and the cards: painting a spot twice costs time.
    let (h, next, next_h) = if snap.dual_standby {
        (DUAL_H, CARD_Y + DUAL_H + 2, DUAL_H)
    } else {
        (SINGLE_H, STBY_Y, 15)
    };
    let end = next + next_h;
    for (x, y, w, h) in [
        (0, STATUS_H, SCREEN_W, CARD_Y - STATUS_H),
        (0, CARD_Y, PANEL_X, SCREEN_H - CARD_Y),
        (SCREEN_W - PANEL_X, CARD_Y, PANEL_X, SCREEN_H - CARD_Y),
        (PANEL_X, CARD_Y + h, PANEL_W, next - CARD_Y - h),
        (PANEL_X, end, PANEL_W, SCREEN_H - end),
    ] {
        backdrop::paint_background(lcd, &mut |a, b| app.storage_mut().read_raw(a, b), unsafe { BG_PRESENT }, x, y, w, h, false, t.bg);
    }
    // The status strip: a rule under it with its ends in the theme's colour.
    fill(lcd, 0, 0, SCREEN_W, STATUS_H, t.card);
    fill(lcd, 0, STATUS_H - 1, SCREEN_W, 1, t.accent);
    fill(lcd, 16, STATUS_H - 1, SCREEN_W - 32, 1, t.line);
    fill(lcd, BATTERY_DIVIDER, 2, 1, 9, t.line);
    draw_flags(lcd, app);

    for i in 0..2 {
        if has_box(snap, i) {
            let h = if snap.dual_standby { DUAL_H } else { SINGLE_H };
            panel(lcd, card_y(snap, i), h, 5, if i == snap.master_index { t.accent } else { t.line });
            draw_header(lcd, app, snap, i);
            draw_box(lcd, app, snap, i);
            draw_details(lcd, app, snap, i);
        } else {
            panel(lcd, STBY_Y, 15, 4, t.line);
            draw_standby_line(lcd, app, i);
        }
    }
    if !snap.dual_standby {
        fill(lcd, LEFT, CARD_Y + 66, SCREEN_W - 2 * LEFT, 1, t.line);
        if !snap.is_transmitting {
            // The meter's scale: a number under every other bar.
            let spread = MonoFont { character_spacing: 8, ..FONT_6X10 };
            Text::with_baseline("13579", Point::new(LEFT, SCALE_Y), MonoTextStyle::new(&spread, t.dim), Baseline::Top)
                .draw(lcd)
                .ok();
            text_right(lcd, "+40", LEFT + 92, SCALE_Y, t.dim);
        }
    }
}

pub fn draw_standby<D>(lcd: &mut D, app: &mut app::App, cache: &mut Cache)
where
    D: DrawTarget<Color = Rgb565>,
{
    let snap = Snapshot::capture(app);

    let overlay_active = snap.overlay_active();
    let full = match cache.structural.as_ref() {
        None => true,
        Some(p) => {
            p.overlay_active() != overlay_active
                || (overlay_active
                    && (p.tx_prohibited, p.no_channels_notice)
                        != (snap.tx_prohibited, snap.no_channels_notice))
                || p.dual_standby != snap.dual_standby
                || p.master_index != snap.master_index
                || p.is_transmitting != snap.is_transmitting
        }
    };

    if full {
        full_redraw(lcd, app, &snap);
        cache.tx_elapsed = None;
    } else if !overlay_active {
        let prev = cache.structural.unwrap();

        if prev.flags() != snap.flags() {
            draw_flags(lcd, app);
        }
        if snap.is_transmitting {
            let secs = app.tx_elapsed_seconds();
            if cache.tx_elapsed != Some(secs) {
                cache.tx_elapsed = Some(secs);
                draw_flags(lcd, app);
            }
        }

        for i in 0..2usize {
            let p = &prev.sides[i];
            let s = &snap.sides[i];
            let is_master = i == snap.master_index;
            let channel_changed = (p.is_channel_mode, p.channel_num) != (s.is_channel_mode, s.channel_num);
            let dtmf_changed = prev.dtmf_dial_active != snap.dtmf_dial_active
                || (snap.dtmf_dial_active && prev.dtmf_dial_len != snap.dtmf_dial_len);

            if !has_box(&snap, i) {
                if channel_changed || p.freq_hz != s.freq_hz || dtmf_changed {
                    draw_standby_line(lcd, app, i);
                }
                continue;
            }
            let input_changed = if is_master {
                (prev.channel_input_len, prev.freq_input_len) != (snap.channel_input_len, snap.freq_input_len)
            } else {
                dtmf_changed
            };
            if input_changed || channel_changed || p.freq_hz != s.freq_hz {
                draw_header(lcd, app, &snap, i);
                draw_box(lcd, app, &snap, i);
            }
            if (p.modulation, p.power, p.subaudio_tx, p.subaudio_rx, p.offset_hz, p.freq_dir, p.wide_band, p.reversed)
                != (s.modulation, s.power, s.subaudio_tx, s.subaudio_rx, s.offset_hz, s.freq_dir, s.wide_band, s.reversed)
            {
                draw_details(lcd, app, &snap, i);
            }
        }
    }
    // else: an unchanged overlay, already painted.

    cache.structural = Some(snap);

    draw_battery(lcd, app, &mut cache.battery, full);
    for i in 0..2usize {
        if has_box(&snap, i) {
            draw_rx_status(lcd, app, &snap, i, &mut cache.rx_status[i], full);
        }
    }
    if full || !overlay_active {
        draw_meter(lcd, app, &snap, &mut cache.meter, full);
    }
    // Last, over everything else.
    if full && overlay_active {
        let t = theme::t();
        let (label, color) =
            if snap.tx_prohibited { ("TX PROHIBITED", t.alert) } else { ("NO CHANNELS", t.warn) };
        draw_overlay(lcd, label, color);
    }
}

fn draw_overlay<D>(lcd: &mut D, label: &str, color: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    let w = label.len() as i32 * SMALL_W + 23;
    let x = (SCREEN_W - w) / 2;
    let y = SCREEN_H / 2 - 12;
    fill(lcd, x, y, w, 25, theme::t().bg);
    icons::draw_outline(lcd, Point::new(x, y), Size::new(w as u32, 25), color);
    text(lcd, label, x + 12, y + 8, color);
}

// ---- status bar ----

fn draw_flags<D>(lcd: &mut D, app: &mut app::App)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let y = 2;
    fill(lcd, LEFT, y, BATTERY_DIVIDER - LEFT, 10, t.card);
    // With dual watch on, the cards say which side is which.
    let side = match (app.dual_standby_enabled(), app.master_index()) {
        (true, _) => "DW",
        (false, 0) => "A",
        (false, _) => "B",
    };
    let mut x = text(lcd, side, LEFT, y, t.accent) + GAP;

    if app.is_transmitting() {
        let secs = app.tx_elapsed_seconds();
        let mut buf: TextBuf<8> = TextBuf::new();
        buf.write_str("TX ").ok();
        num(&mut buf, secs / 60, 1);
        buf.write_str(":").ok();
        num(&mut buf, secs % 60, 2);
        text(lcd, buf.as_str(), x, y, t.alert);
        return;
    }
    if app.is_key_locked() {
        icons::draw_padlock(lcd, x, y, t.warn);
        x += 8 + GAP;
    }
    for (on, label, color) in [
        (true, app.chan_mode_short(), t.dim),
        (app.vox_enabled(), "VOX", t.ok),
        (app.power_save_active(), "PS", t.dim),
    ] {
        // The last ones give way when everything is on at once.
        if on && x + label.len() as i32 * SMALL_W < BATTERY_DIVIDER {
            x = text(lcd, label, x, y, color) + GAP;
        }
    }
}

fn draw_battery<D>(lcd: &mut D, app: &mut app::App, last: &mut Option<(u8, u16)>, force: bool)
where
    D: DrawTarget<Color = Rgb565>,
{
    let state = (app.battery_bars(), app.battery_voltage_cv());
    if !force && *last == Some(state) {
        return;
    }
    *last = Some(state);
    let (bars, cv) = state;
    let t = theme::t();
    fill(lcd, BATTERY_DIVIDER + 1, 2, SCREEN_W - BATTERY_DIVIDER - 1, 10, t.card);
    let mut volts: TextBuf<8> = TextBuf::new();
    num(&mut volts, cv as u32 / 100, 1);
    volts.write_str(".").ok();
    num(&mut volts, cv as u32 / 10 % 10, 1);
    volts.write_str("V").ok();
    let charge = match bars {
        0 | 1 => t.alert,
        2 => t.warn,
        _ => t.ok,
    };
    text_right(lcd, volts.as_str(), BATTERY_X - 3, 2, charge);
    icons::draw_battery(lcd, BATTERY_X, 2, bars, t.dim, charge);
}

// ---- the active side ----

/// Channel number and name (or the frequency, under a large name).
fn draw_header<D>(lcd: &mut D, app: &mut app::App, snap: &Snapshot, i: usize)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let y = header_y(snap, i);
    let is_master = i == snap.master_index;
    let (mut label_color, color) = if is_master { (t.accent, t.text) } else { (t.dim, t.dim) };
    fill(lcd, LEFT, y, RX_X - LEFT, 10, t.card);

    let mut x = LEFT;
    if snap.dual_standby {
        x = text(lcd, SIDES[i], x, y, label_color) + GAP;
    }
    let mut label: TextBuf<8> = TextBuf::new();
    if is_master && app.channel_input_len() > 0 {
        let len = app.channel_input_len();
        label.write_str("CH ").ok();
        for pos in 0..3usize {
            if pos + len < 3 {
                label.write_str("-").ok();
            } else {
                num(&mut label, app.freq_input_digit(pos + len - 3) as u32, 1);
            }
        }
        label_color = t.warn;
    } else if app.side_is_channel_mode(i) {
        label.write_str("CH ").ok();
        num(&mut label, app.side_channel_num(i) as u32 + 1, 3);
    } else {
        label.write_str("VFO").ok();
    }
    x = text(lcd, label.as_str(), x, y, label_color) + GAP;

    if !is_master && app.dtmf_dial_active() {
        return;
    }
    if name_big(app, i) {
        let mut freq: TextBuf<12> = TextBuf::new();
        freq_text(&mut freq, shown_freq(app, i), 5);
        text(lcd, freq.as_str(), x, y, color);
    } else if app.side_is_channel_mode(i) {
        text(lcd, app.side_name_str(i), x, y, color);
    }
}

/// The large readout: digits, the name in channel mode, typing, or DTMF.
fn draw_box<D>(lcd: &mut D, app: &mut app::App, snap: &Snapshot, i: usize)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let (y, h, pad) = if snap.dual_standby { (12, 30, 1) } else { (13, 38, 5) };
    let y = card_y(snap, i) + y;
    let is_master = i == snap.master_index;
    paint_backdrop(lcd, app, y, h, true);
    let y = y + pad;
    let (color, name_color) = if is_master { (t.accent, t.text) } else { (t.dim, t.dim) };

    if is_master && app.freq_input_len() > 0 {
        big_freq(lcd, 0, y, t.warn, Some(app));
    } else if !is_master && app.dtmf_dial_active() {
        draw_dtmf(lcd, app, LEFT, y + 9);
    } else if name_big(app, i) {
        // Letters 3 pixels wide while they fit between the margins, else 2.
        let name = app.side_name_str(i);
        let count = name.len() as i32;
        let scale_x = if count <= 8 { 3 } else { 2 };
        let x = (SCREEN_W + 1 - count * SMALL_W * scale_x) / 2;
        let mut big = Scaled { lcd, x, y, scale_x };
        text(&mut big, name, 0, 0, name_color);
    } else {
        big_freq(lcd, shown_freq(app, i), y, color, None);
    }
}

// ---- symbols ----

// Seven-row pixel symbols, one u16 per row, the leftmost pixel in the
// highest of the symbol's `w` bits.
const WIDE: [u16; 7] = [
    0b10000000001, 0b10010001001, 0b10100000101, 0b11111111111, 0b10100000101, 0b10010001001, 0b10000000001,
];
const NARROW: [u16; 7] = [
    0b00000100000, 0b01000100010, 0b00100100100, 0b11110101111, 0b00100100100, 0b01000100010, 0b00000100000,
];
const CT: [u16; 7] = [
    0b0111011111, 0b1000000100, 0b1000000100, 0b1000000100, 0b1000000100, 0b1000000100, 0b0111000100,
];
const DCS: [u16; 7] = [
    0b11100011100111, 0b10010100001000, 0b10010100001000, 0b10010100000110, 0b10010100000001, 0b10010100000001,
    0b11100011101110,
];
const UP: [u16; 7] = [0b0001000, 0b0011100, 0b0101010, 0b1001001, 0b0001000, 0b0001000, 0b0001000];
const DOWN: [u16; 7] = [0b0001000, 0b0001000, 0b0001000, 0b1001001, 0b0101010, 0b0011100, 0b0001000];

/// Draws a symbol with its top at `y`; returns the x for the next one.
#[inline(never)]
fn glyph<D>(lcd: &mut D, x: i32, y: i32, w: i32, rows: &[u16; 7], color: Rgb565) -> i32
where
    D: DrawTarget<Color = Rgb565>,
{
    for (r, &bits) in rows.iter().enumerate() {
        for c in 0..w {
            if bits >> (w - 1 - c) & 1 != 0 {
                fill(lcd, x + c, y + r as i32, 1, 1, color);
            }
        }
    }
    x + w
}

/// Power as three rising bars, lit up to the level, and bandwidth as arrows
/// spread out (wide) or pinched in (narrow). Returns the x after them.
fn power_and_width<D>(lcd: &mut D, app: &app::App, i: usize, x: i32, y: i32) -> i32
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let level = match app.side_power(i) {
        Power::Low => 1,
        Power::Mid => 2,
        Power::High => 3,
    };
    for b in 0..3 {
        let h = 3 + 2 * b;
        fill(lcd, x + b * 3, y + 7 - h, 2, h, if b < level { t.ok } else { t.card_hi });
    }
    let (rows, color) = if app.side_wide_band(i) { (&WIDE, t.ok) } else { (&NARROW, t.warn) };
    glyph(lcd, x + 8 + GAP - 1, y, 11, rows, color)
}

/// The squelch tone as CT or DCS. Returns the x after it, or `x` if none is set.
fn tone_symbol<D>(lcd: &mut D, app: &app::App, i: usize, x: i32, y: i32) -> i32
where
    D: DrawTarget<Color = Rgb565>,
{
    let color = theme::t().accent;
    match (app.side_subaudio_tx(i), app.side_subaudio_rx(i)) {
        (SubAudio::None, SubAudio::None) => x,
        (_, SubAudio::Dcs { .. }) | (SubAudio::Dcs { .. }, SubAudio::None) => glyph(lcd, x, y, 14, &DCS, color),
        _ => glyph(lcd, x, y, 10, &CT, color),
    }
}

/// How a side transmits and receives. Dual layout: the symbols, on the
/// meter's row. Single: a row with the mode, the symbols, the tone's value and
/// the shift, or REV while it is reversed.
fn draw_details<D>(lcd: &mut D, app: &mut app::App, snap: &Snapshot, i: usize)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    if snap.dual_standby {
        let y = meter_y(snap, i) + 1;
        fill(lcd, TAGS_X, y, RIGHT - TAGS_X, 7, t.card);
        tone_symbol(lcd, app, i, TAGS_X, y);
        power_and_width(lcd, app, i, TAGS_X + 14 + GAP - 1, y);
        return;
    }
    let y = CARD_Y + 54;
    fill(lcd, LEFT, y, SCREEN_W - 2 * LEFT, 10, t.card);
    let modulation = match app.side_modulation(i) {
        Modulation::Fm => "FM",
        Modulation::Am => "AM",
        Modulation::Usb => "USB",
        Modulation::Cw => "CW",
        Modulation::Cwf => "CWF",
    };
    let x = text(lcd, modulation, LEFT, y, t.ok) + GAP - 1;
    let start = power_and_width(lcd, app, i, x, y + 1) + GAP;
    let mut x = tone_symbol(lcd, app, i, start, y + 1);
    if x != start {
        let tone = tone_text(app.side_subaudio_tx(i), app.side_subaudio_rx(i));
        x = text(lcd, tone.as_str(), x + 3, y, t.text) + GAP - 1;
    }
    let mut shift: TextBuf<8> = TextBuf::new();
    let dir = app.side_freq_dir(i);
    let offset = app.side_offset_hz(i);
    if offset != 0 && (dir == 1 || dir == 2) {
        x = glyph(lcd, x, y + 1, 7, if dir == 1 { &UP } else { &DOWN }, t.accent) + 2;
        num(&mut shift, offset / 1000, 1);
        shift.write_str("K").ok();
    }
    let (label, color) = if app.side_reversed(i) { ("REV", t.alert) } else { (shift.as_str(), t.text) };
    text(lcd, label, x, y, color);
}

/// Single layout: the other side, in the compact standby panel.
fn draw_standby_line<D>(lcd: &mut D, app: &mut app::App, i: usize)
where
    D: DrawTarget<Color = Rgb565>,
{
    let t = theme::t();
    let y = STBY_Y + 3;
    fill(lcd, LEFT, y, RIGHT - LEFT, 10, t.card);
    let x = text(lcd, SIDES[i], LEFT, y, t.accent) + GAP;
    if app.dtmf_dial_active() {
        draw_dtmf(lcd, app, x, y);
        return;
    }
    let hz = app.side_freq_hz(i);
    let mut f: TextBuf<12> = TextBuf::new();
    freq_text(&mut f, hz, 5);
    text_right(lcd, f.as_str(), RIGHT, y, t.text);
    let name = app.side_name_str(i);
    let named = app.side_is_channel_mode(i) && !name.is_empty();
    text(lcd, if named { name } else { "VFO" }, x, y, t.dim);
}

fn draw_dtmf<D>(lcd: &mut D, app: &app::App, x: i32, y: i32)
where
    D: DrawTarget<Color = Rgb565>,
{
    let mut buf: TextBuf<17> = TextBuf::new();
    buf.write_str(">").ok();
    for pos in 0..app.dtmf_dial_capacity() {
        if pos < app.dtmf_dial_len() {
            buf.write_char(dtmf_char(app.dtmf_dial_digit(pos))).ok();
        } else {
            buf.write_str("-").ok();
        }
    }
    text(lcd, buf.as_str(), x, y, theme::t().warn);
}

/// RX / TX / last-signal marker at the right end of a side's header.
fn draw_rx_status<D>(
    lcd: &mut D,
    app: &mut app::App,
    snap: &Snapshot,
    i: usize,
    last: &mut Option<RxStatusText>,
    force: bool,
) where
    D: DrawTarget<Color = Rgb565>,
{
    let is_master = i == app.master_index();
    let kind = if app.is_transmitting() && is_master {
        RxStatusText::Tx
    } else if i == app.watching_index() && (app.is_monitor() || app.rssi_open()) {
        if app.rx_blink_on() {
            RxStatusText::Rx
        } else {
            RxStatusText::None
        }
    } else if app.last_signal_side() == Some(i) {
        RxStatusText::LastSignal
    } else {
        RxStatusText::None
    };
    if !force && *last == Some(kind) {
        return;
    }
    *last = Some(kind);

    let t = theme::t();
    let y = header_y(snap, i);
    fill(lcd, RX_X, y, RIGHT - RX_X, 10, t.card);
    let (label, color) = match kind {
        RxStatusText::Tx => ("TX", t.alert),
        RxStatusText::Rx => ("RX", t.ok),
        RxStatusText::LastSignal => (">>", t.warn),
        RxStatusText::None => return,
    };
    text(lcd, label, RX_X, y, color);
}

/// The tone's value: 88.5 or 023N, with T or R ahead of it when only
/// transmit or only receive uses one, and the receive tone when they differ.
fn tone_text(tx: SubAudio, rx: SubAudio) -> TextBuf<8> {
    let mut out: TextBuf<8> = TextBuf::new();
    let shown = match (tx, rx) {
        (_, SubAudio::None) => {
            out.write_str("T").ok();
            tx
        }
        (SubAudio::None, _) => {
            out.write_str("R").ok();
            rx
        }
        _ => rx,
    };
    match shown {
        SubAudio::Ctcss(v) => {
            num(&mut out, v as u32 / 10, 1);
            out.write_str(".").ok();
            num(&mut out, v as u32 % 10, 1);
        }
        SubAudio::Dcs { code, inverted } => {
            for shift in [6, 3, 0] {
                num(&mut out, (code as u32 >> shift) & 7, 1);
            }
            out.write_str(if inverted { "I" } else { "N" }).ok();
        }
        SubAudio::None => {}
    }
    out
}

fn dtmf_char(v: u8) -> char {
    match v {
        0..=9 => (b'0' + v) as char,
        10..=13 => (b'A' + (v - 10)) as char,
        14 => '*',
        15 => '#',
        _ => '?',
    }
}

/// The frequency in the large digits across the screen, for the scan screen.
pub(super) fn draw_big_freq<D>(lcd: &mut D, hz: u32, y: i32)
where
    D: DrawTarget<Color = Rgb565>,
{
    big_freq(lcd, hz, y, theme::t().accent, None);
}

// ---- meter ----

const S9_SEGMENTS: u8 = 9;
const METER_SEGMENTS: u8 = S9_SEGMENTS + 4;

fn meter_state(app: &app::App) -> MeterState {
    if app.is_transmitting() {
        return MeterState {
            tx: true,
            level: ((app.mic_level() as u16 * METER_SEGMENTS as u16 + 127) / 255) as u8,
            live: true,
            dbm: None,
            side: app.master_index() as u8,
        };
    }
    let live = app.audio_open();
    let peak = if live { Some((app.watching_index(), app.rssi_dbm())) } else { app.last_signal_peak() };
    MeterState {
        tx: false,
        level: peak.map_or(0, |(_, dbm)| app::s_meter_level_of(dbm)),
        live,
        dbm: peak.map(|(_, dbm)| dbm),
        side: peak.map_or(app.master_index(), |(side, _)| side) as u8,
    }
}

fn draw_meter<D>(lcd: &mut D, app: &mut app::App, snap: &Snapshot, last: &mut Option<MeterState>, force: bool)
where
    D: DrawTarget<Color = Rgb565>,
{
    let state = meter_state(app);
    if !force && *last == Some(state) {
        return;
    }
    let side_changed = force || last.map(|prev| prev.side) != Some(state.side);
    let redraw_bar = side_changed || last.is_some_and(|prev| {
        (prev.level, prev.live, prev.tx) != (state.level, state.live, state.tx)
    });
    *last = Some(state);
    let t = theme::t();
    let colors = if !state.live {
        [t.dim; 3]
    } else if state.tx {
        [t.alert; 3]
    } else {
        [t.ok, t.warn, t.alert]
    };

    for side in 0..2 {
        let active = side == state.side as usize;
        // Alone, the meter is the master's whichever side was heard.
        if redraw_bar && has_box(snap, side) && (active || side_changed) {
            let level = if active || !snap.dual_standby { state.level } else { 0 };
            bar(lcd, meter_y(snap, side) + 1, level, colors);
        }
    }
    if snap.dual_standby {
        return;
    }

    // The reading in S-units, over the same in dBm.
    let mut line: TextBuf<12> = TextBuf::new();
    let mut below: TextBuf<12> = TextBuf::new();
    if let Some(dbm) = state.dbm {
        line.write_str("S").ok();
        num(&mut line, app::s_meter_s_number_of(dbm) as u32, 1);
        let over = app::s_meter_over_s9_of(dbm);
        if over > 0 {
            line.write_str("+").ok();
            num(&mut line, over as u32, 1);
        }
        below.write_str("-").ok();
        num(&mut below, dbm.unsigned_abs(), 1);
        below.write_str("dBm").ok();
    } else {
        line.write_str(if state.tx { "MIC" } else { "S--" }).ok();
    }
    for (line, y, color) in [
        (&line, CARD_Y + 70, if state.live { t.text } else { t.dim }),
        (&below, SCALE_Y, t.dim),
    ] {
        fill(lcd, READING_X, y, RIGHT - READING_X, 10, t.card);
        text_right(lcd, line.as_str(), RIGHT, y, color);
    }
}

/// Bars as tall as the text beside them, with a wider gap at S9: colours for
/// S1-S7, S8-S9 and past S9. Ends at x 99.
#[inline(never)]
fn bar<D>(lcd: &mut D, y: i32, level: u8, colors: [Rgb565; 3])
where
    D: DrawTarget<Color = Rgb565>,
{
    let mut x = LEFT;
    for segment in 0..METER_SEGMENTS {
        if segment == S9_SEGMENTS {
            x += 2;
        }
        let color = if segment >= level {
            theme::t().card_hi
        } else {
            colors[usize::from(segment >= S9_SEGMENTS - 2) + usize::from(segment >= S9_SEGMENTS)]
        };
        fill(lcd, x, y, 5, 7, color);
        x += 7;
    }
}
