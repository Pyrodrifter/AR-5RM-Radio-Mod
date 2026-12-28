//! The home screens drawn from lines and boxes: each `ui-*` feature that turns
//! on `ui-face`, and Pebble, has its own file here, with one function, `face`. They share
//! what is in this one: the large letters, which are lines on a 5x7 grid and
//! can be any size, how long ago somebody was heard, and what has to be redrawn.
//! Every part paints its own background, so nothing flickers, and all colours
//! are the theme's. How a face's menus look is in its file too; `list.rs` is what they
//! share. The mode, range and scan screens are the current UI's, on a panel in this style.

#![allow(dead_code)] // No face uses everything here.

use super::list::fill;
use super::theme;
use super::{freq_text, icons, num, TextBuf, SCREEN_H as H, SCREEN_W as W};
use crate::app::{self, ChannelDisplayMode};
use crate::device::radio::{Modulation, Power, SubAudio};
use crate::ui::fonts::FONT_6X10;
use core::fmt::Write as _;
use crate::ui::fonts::MonoTextStyle;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;
use crate::ui::fonts::{Baseline, Text};

/// One length for every text, so that its code is in flash once.
type Str = TextBuf<24>;

include!("tables.rs");
#[cfg(feature = "ui-whisper")]
include!("whisper.rs");
#[cfg(feature = "ui-beacon")]
include!("beacon.rs");
#[cfg(feature = "ui-cockpit")]
include!("cockpit.rs");
#[cfg(feature = "ui-halo")]
include!("halo.rs");
#[cfg(feature = "ui-rescue")]
include!("rescue.rs");
#[cfg(feature = "ui-starship")]
include!("starship.rs");
#[cfg(feature = "ui-dotboard")]
include!("dotboard.rs");
#[cfg(feature = "ui-mochi")]
include!("mochi.rs");
#[cfg(feature = "ui-nixie")]
include!("nixie.rs");
#[cfg(feature = "ui-stencil")]
include!("stencil.rs");
#[cfg(feature = "ui-topo")]
include!("topo.rs");
#[cfg(feature = "ui-duplex")]
include!("duplex.rs");
#[cfg(feature = "ui-terminal")]
include!("terminal.rs");
#[cfg(feature = "ui-poster")]
include!("poster.rs");
#[cfg(feature = "ui-metro")]
include!("metro.rs");
#[cfg(feature = "ui-blueprint")]
include!("blueprint.rs");
#[cfg(feature = "ui-quartz")]
include!("quartz.rs");
#[cfg(feature = "ui-carousel")]
include!("carousel.rs");
#[cfg(feature = "ui-quest")]
include!("quest.rs");
#[cfg(feature = "ui-boarding")]
include!("boarding.rs");
#[cfg(feature = "ui-outrun")]
include!("outrun.rs");
#[cfg(feature = "ui-comic")]
include!("comic.rs");
#[cfg(feature = "ui-cassette")]
include!("cassette.rs");
#[cfg(feature = "ui-dusk")]
include!("dusk.rs");
// Pebble has its own menus; only its home screen is here.
#[cfg(feature = "ui-rounded")]
include!("pebble.rs");

pub(super) trait Lcd: DrawTarget<Color = Rgb565> {}
impl<T: DrawTarget<Color = Rgb565>> Lcd for T {}

/// The UV-21R's portrait screen.
const TALL: bool = cfg!(feature = "uv21r-nrf");
const SIDES: [&str; 2] = ["A", "B"];
/// The signal meter's steps; from the tenth on it is over S9.
const LEVELS: i32 = 13;

// What changed, for a face's `what`.
/// The screen is empty: draw what never changes too.
const BASE: u8 = 1;
/// A channel, frequency, name, setting of a side, or what is being typed.
const TITLE: u8 = 2;
/// Lock, VOX, battery, or how long you have been talking.
const STATUS: u8 = 4;
/// Somebody started or stopped talking.
const LIVE: u8 = 8;
const METER: u8 = 16;
/// A second went by.
const TICK: u8 = 32;
/// What a face makes of the signal, its `shape`, is another.
const DISC: u8 = 64;

struct View {
    snap: Snapshot,
    m: MeterState,
    what: u8,
    /// Seconds since the radio was turned on, and when somebody was last heard on each side.
    now: u32,
    heard: [Option<u32>; 2],
    /// The level on the screen, where only that changed.
    #[cfg(feature = "ui-halo")]
    was: Option<u8>,
    #[cfg(feature = "ui-carousel")]
    wheel: Wheel,
    #[cfg(feature = "ui-terminal")]
    log: Log,
}

impl View {
    fn has(&self, what: u8) -> bool {
        self.what & what != 0
    }
    /// The side in use.
    fn main(&self) -> usize {
        self.snap.master_index
    }
    /// Dual watch: both sides are listened to, so both get the same room.
    fn dual(&self) -> bool {
        self.snap.dual_standby
    }
    /// The signal on a side, or the last one's peak.
    fn level(&self, i: usize) -> i32 {
        if self.m.side as usize == i { self.m.level as i32 } else { 0 }
    }
    /// A side's colour: red while you talk on it, green while it is heard, or `idle`.
    fn glow(&self, i: usize, idle: Rgb565) -> Rgb565 {
        let t = theme::t();
        if self.m.tx && self.main() == i { t.alert } else if self.heard_on(i) { t.ok } else { idle }
    }
    /// The side somebody is being heard on.
    fn heard_on(&self, i: usize) -> bool {
        self.m.live && !self.m.tx && self.m.side as usize == i
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Snapshot {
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
    sides: [Side; 2],
}

#[derive(Clone, Copy, PartialEq)]
struct Side {
    hz: u32,
    tx_hz: u32,
    channel: Option<u16>,
    modulation: Modulation,
    power: Power,
    tx_tone: SubAudio,
    rx_tone: SubAudio,
    /// Transmits above (1) or below (2) where it receives, by so much.
    dir: u8,
    offset: u32,
    wide: bool,
    reversed: bool,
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

pub(super) struct Cache {
    snap: Option<Snapshot>,
    meter: Option<MeterState>,
    battery: (u8, u16),
    talked: u32,
    drawn: u32,
    // These stay when the screen is left for a menu; see `forget`.
    now: u32,
    heard: [Option<u32>; 2],
    #[cfg(feature = "ui-terminal")]
    log: Log,
    /// The strongest signal of each of the last seconds, a second's place being `now % HIST`.
    hist: [u8; HIST],
}

impl Cache {
    pub fn new() -> Self {
        Cache {
            snap: None,
            meter: None,
            battery: (0, 0),
            talked: 0,
            drawn: 0,
            now: 0,
            heard: [None; 2],
            #[cfg(feature = "ui-terminal")]
            log: [(0, 0, 0); 4],
            hist: [0; HIST],
        }
    }

    /// Everything has to be drawn again.
    pub fn forget(&mut self) {
        self.snap = None;
    }

    /// Notes what is being heard. Called all the time, also while a menu is open.
    pub fn listen(&mut self, app: &app::App) {
        let now = crate::hal::uptime::now32() / 10_000;
        let heard = app.audio_open() && !app.is_transmitting() && !app.is_monitor();
        let side = app.watching_index() & 1;
        #[cfg(feature = "ui-terminal")]
        if heard || app.is_transmitting() {
            let who = if heard { 1 + side as u8 } else { 3 };
            note(&mut self.log, who, now);
        }
        if heard {
            self.heard[side] = Some(now);
        }
        if HIST > 1 {
            for k in 0..now.wrapping_sub(self.now).min(HIST as u32) {
                self.hist[now.wrapping_sub(k) as usize % HIST] = 0;
            }
            let last = &mut self.hist[now as usize % HIST];
            if heard {
                *last = (*last).max(app::s_meter_level_of(app.rssi_dbm()));
            }
        }
        self.now = now;
    }
}

fn capture(app: &app::App) -> Snapshot {
    let side = |i: usize| Side {
        hz: if app.is_transmitting() && i == app.master_index() { app.side_tx_freq_hz(i) } else { app.side_freq_hz(i) },
        tx_hz: app.side_tx_freq_hz(i),
        channel: if app.side_is_channel_mode(i) { Some(app.side_channel_num(i)) } else { None },
        modulation: app.side_modulation(i),
        power: app.side_power(i),
        tx_tone: app.side_subaudio_tx(i),
        rx_tone: app.side_subaudio_rx(i),
        dir: if app.side_offset_hz(i) == 0 { 0 } else { app.side_freq_dir(i) },
        offset: app.side_offset_hz(i),
        wide: app.side_wide_band(i),
        reversed: app.side_reversed(i),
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

fn meter_state(app: &app::App) -> MeterState {
    if app.is_transmitting() {
        let level = ((app.mic_level() as u16 * LEVELS as u16 + 127) / 255) as u8;
        return MeterState { tx: true, level, live: true, dbm: None, side: app.master_index() as u8 };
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

pub fn draw_standby(lcd: &mut impl Lcd, app: &mut app::App, cache: &mut Cache) {
    let snap = capture(app);
    let m = meter_state(app);
    let battery = (app.battery_bars(), app.battery_voltage_cv() / 10);
    let talked = if snap.is_transmitting { app.tx_elapsed_seconds() } else { 0 };
    let notice = |s: &Snapshot| (s.tx_prohibited, s.no_channels_notice);
    let covered = notice(&snap) != (false, false);

    let mut what = 0;
    match (cache.snap, cache.meter) {
        // Where things are depends on these two.
        (Some(p), Some(q)) if (notice(&p), p.dual_standby, p.master_index) == (notice(&snap), snap.dual_standby, snap.master_index) => {
            if covered {
                return;
            }
            if (p.power_save, p.vox, p.key_locked) != (snap.power_save, snap.vox, snap.key_locked) || (cache.battery, cache.talked) != (battery, talked) {
                what |= STATUS;
            }
            if (Snapshot { power_save: snap.power_save, vox: snap.vox, key_locked: snap.key_locked, ..p }) != snap {
                what |= TITLE | STATUS;
            }
            if (q.live, q.tx, q.side) != (m.live, m.tx, m.side) {
                what |= LIVE | STATUS;
            }
            if q != m {
                what |= METER;
            }
            #[cfg(any(feature = "ui-poster", feature = "ui-comic"))]
            if shape(&q) != shape(&m) {
                what |= DISC;
            }
            if TICKS && cache.drawn != cache.now {
                // After a pause, everything since then.
                what |= if cache.now.wrapping_sub(cache.drawn) > 1 { u8::MAX } else { TICK };
            }
        }
        _ => {
            what = u8::MAX;
            if CLEARS {
                #[cfg(feature = "ui-rounded")]
                sand(lcd, app);
                #[cfg(not(feature = "ui-rounded"))]
                fill(lcd, 0, 0, W, H, theme::t().bg);
            }
        }
    }
    if what == 0 {
        return;
    }
    let v = View {
        snap,
        m,
        what,
        now: cache.now,
        heard: cache.heard,
        #[cfg(feature = "ui-halo")]
        was: cache.meter.filter(|_| what & LIVE == 0).map(|q| q.level),
        #[cfg(feature = "ui-terminal")]
        log: cache.log,
        #[cfg(feature = "ui-carousel")]
        wheel: if what & TITLE != 0 { wheel(app) } else { [Str::new(); 4] },
    };
    face(lcd, app, &v, &cache.hist);
    if covered {
        let t = theme::t();
        let (label, color) = if snap.tx_prohibited { ("TX PROHIBITED", t.alert) } else { ("NO CHANNELS", t.warn) };
        let w = label.len() as i32 * 6 + 23;
        let (x, y) = ((W - w) / 2, H / 2 - 12);
        fill(lcd, x, y, w, 25, t.bg);
        icons::draw_outline(lcd, Point::new(x, y), Size::new(w as u32, 25), color);
        text(lcd, label, x + 12, y + 8, color);
    }
    cache.snap = Some(snap);
    cache.meter = Some(m);
    cache.battery = battery;
    cache.talked = talked;
    cache.drawn = cache.now;
}

// ---- small text ----

/// Text with its top at `y`; returns the x after it.
#[inline(never)]
pub(super) fn text(lcd: &mut impl Lcd, s: &str, x: i32, y: i32, color: Rgb565) -> i32 {
    Text::with_baseline(s, Point::new(x, y), MonoTextStyle::new(&FONT_6X10, color), Baseline::Top).draw(lcd).ok();
    x + s.len() as i32 * 6
}

#[derive(Clone, Copy, PartialEq)]
enum Align {
    Left,
    Mid,
    Right,
}
use Align::*;

/// Small text in a strip `w` wide and 10 high, cut off where that ends. The transmit time
/// goes without its `TX` first.
#[inline(never)]
fn cell(lcd: &mut impl Lcd, s: &str, x: i32, y: i32, w: i32, align: Align, (ink, bg): (Rgb565, Rgb565)) {
    let room = (w / 6) as usize;
    let s = if s.len() > room { s.strip_prefix("TX ").unwrap_or(s) } else { s };
    let s = &s[..s.len().min(room)];
    let free = w - s.len() as i32 * 6;
    let left = match align {
        Left => 0,
        Mid => free / 2,
        Right => free,
    };
    back(lcd, x, y, w, 10, bg);
    text(lcd, s, x + left, y, ink);
}

/// Small letters turned on their side, reading up (or down), in a strip 10 wide and `h` high.
#[inline(never)]
fn turned(lcd: &mut impl Lcd, s: &str, x: i32, y: i32, h: i32, up: bool, align: Align, (ink, bg): (Rgb565, Rgb565)) {
    let s = &s[..s.len().min((h / 6) as usize)];
    let free = h - s.len() as i32 * 6;
    let start = match align {
        Left => 0,
        Mid => free / 2,
        Right => free,
    };
    let area = Rectangle::new(Point::new(x, y), Size::new(10, h as u32));
    let pixels = area.points().map(|p| {
        let (dx, dy) = (p.x - x, p.y - y);
        let (along, down) = if up { (h - 1 - dy - start, dx) } else { (dy - start, 9 - dx) };
        let b = if along >= 0 { s.as_bytes().get(along as usize / 6).copied().unwrap_or(b' ') } else { b' ' };
        if FONT_6X10.lit(b, along.max(0) % 6, down) { ink } else { bg }
    });
    lcd.fill_contiguous(&area, pixels).ok();
}

/// The small letters with larger pixels, `kx` by `ky`, in a strip `w` wide and `10 ky` high.
#[inline(never)]
fn blocks(lcd: &mut impl Lcd, s: &str, x: i32, y: i32, w: i32, (kx, ky): (i32, i32), align: Align, (ink, bg): (Rgb565, Rgb565)) {
    let s = &s[..s.len().min((w / (6 * kx)) as usize)];
    let free = w - s.len() as i32 * 6 * kx;
    let start = match align {
        Left => 0,
        Mid => free / 2,
        Right => free,
    };
    let area = Rectangle::new(Point::new(x, y), Size::new(w as u32, 10 * ky as u32));
    let pixels = area.points().map(|p| {
        let at = p.x - x - start;
        let b = if at >= 0 { s.as_bytes().get((at / (6 * kx)) as usize).copied().unwrap_or(b' ') } else { b' ' };
        if FONT_6X10.lit(b, at.max(0) / kx % 6, (p.y - y) / ky) { ink } else { bg }
    });
    lcd.fill_contiguous(&area, pixels).ok();
}

/// A disc.
#[inline(never)]
fn disc(lcd: &mut impl Lcd, x: i32, y: i32, r: i32, color: Rgb565) {
    for dy in -r..=r {
        let half = (0..=r).rev().find(|k| k * k + dy * dy <= r * r + r).unwrap_or(0);
        fill(lcd, x - half, y + dy, 2 * half + 1, 1, color);
    }
}

/// The colours of a menu row or title: its label, its value, and what is behind them.
pub(super) type Inks = (Rgb565, Rgb565, Rgb565);

/// Where things are in a face's menus.
pub(super) struct Menu {
    /// The title's strip: its top and height.
    pub title: (i32, i32),
    /// The first row's top, a row's height, and how much of that is left free under it.
    pub top: i32,
    pub row: i32,
    pub gap: i32,
    /// Where the text begins, and how far from the right edge it ends.
    pub left: i32,
    pub right: i32,
    /// What stays free below the last row.
    pub foot: i32,
    /// Letters twice as large where they fit.
    pub big: bool,
    /// The rows next to the selected one look different too.
    pub wheel: bool,
    /// The panel on the range and scan screens: round corners, and how wide its edge is
    /// on the left, top, right and bottom.
    pub round: bool,
    pub edge: (i32, i32, i32, i32),
}

/// The panel behind the range and scan screens' readouts.
#[inline(never)]
pub(super) fn panel(lcd: &mut impl Lcd, y: i32, h: i32, _: i32, color: Rgb565) {
    let (a, b, c, d) = MENU.edge;
    let shape = if MENU.round { round } else { fill };
    shape(lcd, 2, y, W - 4, h, color);
    shape(lcd, 2 + a, y + b, W - 4 - a - c, h - b - d, theme::t().card);
    // The scan screen's is a window on the sky.
    #[cfg(feature = "ui-outrun")]
    if h > 40 {
        scene(lcd, 3, y + 1, W - 6, h - 2);
    }
}

#[cfg(feature = "ui-outrun")]
pub(super) fn scene(lcd: &mut impl Lcd, x: i32, y: i32, w: i32, h: i32) {
    back(lcd, x, y, w, h, theme::t().bg);
}

/// The frequency across the scan screen.
pub(super) fn draw_big_freq(lcd: &mut impl Lcd, hz: u32, y: i32) {
    let t = theme::t();
    let bg = if cfg!(any(feature = "ui-outrun", feature = "ui-rounded")) { t.bg } else { t.card };
    let s = mhz(hz, 3);
    // A terminal has one font.
    #[cfg(feature = "ui-terminal")]
    blocks(lcd, s.as_str(), 8, y + 3, W - 16, (if TALL { 2 } else { 3 }, 2), Left, (t.accent, bg));
    #[cfg(not(feature = "ui-terminal"))]
    big(lcd, s.as_str(), 8, y, W - 16, 18, 26, 3, Left, (t.accent, bg));
}

// ---- large letters ----

/// `k` sixteenths of the way from `a` to `b`. The CPS draws the same colours in its pictures.
fn blend(a: Rgb565, b: Rgb565, k: i32) -> Rgb565 {
    let m = |a: u8, b: u8| ((a as i32 * (16 - k) + b as i32 * k) >> 4) as u8;
    Rgb565::new(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// One letter in a cell of `w` by `h`, its lines `t` thick with smooth edges.
#[cfg(not(any(feature = "ui-outrun", feature = "ui-comic")))]
#[inline(never)]
fn letter(lcd: &mut impl Lcd, ch: u8, x: i32, y: i32, w: i32, h: i32, t: i32, (ink, bg): (Rgb565, Rgb565)) {
    glyph(lcd, ch, x, y, w, h, t, |far, px, py| {
        if cut(ch, px, w) { bg } else { over(x + px, y + py, bg, ink, edge(far, t)) }
    });
}

/// The same with a rim around the tall ones that is part of the cell.
#[cfg(any(feature = "ui-outrun", feature = "ui-comic"))]
#[inline(never)]
fn letter(lcd: &mut impl Lcd, ch: u8, x: i32, y: i32, w: i32, h: i32, t: i32, (ink, bg): (Rgb565, Rgb565)) {
    // Narrow letters get thinner lines and a thinner rim.
    let t = if h > 16 { t.min(w / 4) } else { t };
    let (all, rim) = if h > 16 { (t + if w < 16 { 2 } else { 4 }, rim()) } else { (t, bg) };
    let inner = (t + 1) * (t + 1) * 64;
    glyph(lcd, ch, x, y, w, h, all, |far, px, py| {
        if far < inner || all == t {
            blend(rim, chrome(ink, py, h), edge(far.min(inner), t))
        } else {
            over(x + px, y + py, bg, rim, edge(far, all))
        }
    });
}

// Large letters can be of two colours, one above the other.
#[cfg(not(feature = "ui-outrun"))]
fn chrome(ink: Rgb565, _: i32, _: i32) -> Rgb565 {
    ink
}

/// How much of a pixel a line covers, in sixteenths, from what `glyph` gives.
fn edge(far: i32, t: i32) -> i32 {
    let r = t * 8;
    let (inner, outer) = ((r - 8) * (r - 8), (r + 8) * (r + 8));
    ((outer - far).min(outer - inner) * 8 / (outer - inner)) * 2
}

// What a face can change about its letters: the bridges of a stencil, and paper that isn't plain.
#[cfg(not(feature = "ui-stencil"))]
fn cut(_: u8, _: i32, _: i32) -> bool {
    false
}
/// `k` sixteenths of a letter's colour over what is behind it. Where that is a mix of
/// two colours already, a face finds one that is near: the CPS only knows mixes of two.
#[cfg(not(any(feature = "ui-outrun", feature = "ui-dusk")))]
#[inline(always)]
fn over(x: i32, y: i32, bg: Rgb565, ink: Rgb565, k: i32) -> Rgb565 {
    blend(ground(x, y, bg), ink, k)
}
#[cfg(not(any(feature = "ui-blueprint", feature = "ui-outrun", feature = "ui-comic", feature = "ui-dusk")))]
fn ground(_: i32, _: i32, bg: Rgb565) -> Rgb565 {
    bg
}
#[cfg(not(any(feature = "ui-blueprint", feature = "ui-outrun", feature = "ui-comic", feature = "ui-dusk")))]
use fill as back;
#[cfg(any(feature = "ui-outrun", feature = "ui-comic", feature = "ui-dusk"))]
#[inline(never)]
fn back(lcd: &mut impl Lcd, x: i32, y: i32, w: i32, h: i32, bg: Rgb565) {
    if w > 0 && h > 0 {
        let area = Rectangle::new(Point::new(x, y), Size::new(w as u32, h as u32));
        lcd.fill_contiguous(&area, area.points().map(|p| ground(p.x, p.y, bg))).ok();
    }
}

/// A letter's pixels, each painted by its square distance from the nearest line in
/// 256ths of a pixel, and its place in the cell.
#[inline(always)]
fn glyph(lcd: &mut impl Lcd, ch: u8, x: i32, y: i32, w: i32, h: i32, t: i32, paint: impl Fn(i32, i32, i32) -> Rgb565) {
    let ch = ch.to_ascii_uppercase();
    let mut i = 0;
    for _ in 0..CHARS.iter().position(|&c| c == ch).unwrap_or(0) {
        while STROKES[i] < 128 {
            i += 1;
        }
        i += 1;
    }
    // In sixteenths of a pixel. The flag marks a line's last point.
    let r = t * 8;
    let mut p = [(0i32, 0i32, false); 20];
    let mut n = 0;
    loop {
        let b = STROKES[i] as i32;
        p[n] = (r + (b & 63) % 5 * (w * 16 - 2 * r) / 4, r + (b & 63) / 5 * (h * 16 - 2 * r) / 6, b & 64 != 0);
        n += 1;
        i += 1;
        if b & 128 != 0 {
            break;
        }
    }
    let outer = (r + 8) * (r + 8);
    let (mut px, mut py) = (0, 0);
    let pixels = core::iter::from_fn(|| {
        let (cx, cy) = (px * 16 + 8, py * 16 + 8);
        let at = (px, py);
        px += 1;
        if px == w {
            px = 0;
            py += 1;
        }
        let mut best = outer;
        for k in 0..n - 1 {
            if p[k].2 {
                continue;
            }
            let (ax, ay) = (cx - p[k].0, cy - p[k].1);
            let (bx, by) = (p[k + 1].0 - p[k].0, p[k + 1].1 - p[k].1);
            // Most lines are too far away to matter.
            let far = |a: i32, b: i32| a.min(a - b) > r + 8 || a.max(a - b) < -r - 8;
            if far(ax, bx) || far(ay, by) {
                continue;
            }
            let (dot, len) = (ax * bx + ay * by, bx * bx + by * by);
            best = best.min(if dot <= 0 {
                ax * ax + ay * ay
            } else if dot >= len {
                (ax - bx) * (ax - bx) + (ay - by) * (ay - by)
            } else {
                // From the nearest point on the line, to a 256th of its length.
                let q = dot * 256 / len;
                let (dx, dy) = (ax - bx * q / 256, ay - by * q / 256);
                dx * dx + dy * dy
            });
        }
        Some(paint(best, at.0, at.1))
    });
    lcd.fill_contiguous(&Rectangle::new(Point::new(x, y), Size::new(w as u32, h as u32)), pixels).ok();
}

/// A line of large letters in a strip `w` wide, each at most `max` wide.
#[inline(never)]
fn big(lcd: &mut impl Lcd, s: &str, x: i32, y: i32, w: i32, max: i32, h: i32, t: i32, align: Align, c: (Rgb565, Rgb565)) {
    let slim = |b: u8| b == b'.' || b == b':';
    let n = s.len().max(1) as i32;
    let halves = 2 * n - s.bytes().filter(|&b| slim(b)).count() as i32;
    let gap = if w / n > 12 { t / 2 + 2 } else { 2 };
    let wide = ((w - gap * (n - 1)) * 2 / halves).min(max).max(3);
    let size = |b: u8| if slim(b) { wide / 2 } else { wide };
    let used = s.bytes().map(|b| size(b) + gap).sum::<i32>() - gap;
    let mut at = x + match align {
        Left => 0,
        Mid => (w - used) / 2,
        Right => w - used,
    };
    back(lcd, x, y, at - x, h, c.1);
    for b in s.bytes() {
        let wide = size(b);
        if b == b' ' {
            back(lcd, at, y, wide, h, c.1);
        } else {
            letter(lcd, b, at, y, wide, h, t.min(wide / 3 + 1), c);
        }
        back(lcd, at + wide, y, gap.min(x + w - at - wide).max(0), h, c.1);
        at += wide + gap;
    }
    back(lcd, at, y, (x + w - at).max(0), h, c.1);
}

/// Splits a name at the space nearest its middle.
fn split(s: &str) -> [&str; 2] {
    let len = s.len();
    for d in 0..len {
        let at = if d & 1 == 0 { (len + d) / 2 } else { (len - d) / 2 };
        if let (Some(a), Some(b)) = (s.get(..at), s.get(at + 1..)) {
            if s.as_bytes()[at] == b' ' {
                return [a, b];
            }
        }
    }
    [s, ""]
}

/// A name on one line `one` letters long at most, or on two. One without a space is
/// only cut in half where its letters would get too narrow to read.
fn lines(s: &str, one: usize, w: i32) -> [&str; 2] {
    let [a, b] = if s.len() > one { split(s) } else { [s, ""] };
    if b.is_empty() && a.len() as i32 * 8 > w {
        let half = a.len().div_ceil(2);
        return [&a[..half], &a[half..]];
    }
    [a, b]
}

/// A name that fills a box, on one or two lines.
#[inline(never)]
fn name(lcd: &mut impl Lcd, [a, b]: [&str; 2], (x, y, w, h): (i32, i32, i32, i32), max: i32, t: i32, align: Align, c: (Rgb565, Rgb565)) {
    if b.is_empty() {
        // Not much taller than wide.
        let k = (h * 3 / 4).min(w / a.len().max(1) as i32 * 5 / 2).max(h.min(16));
        let top = (h - k) / 2;
        back(lcd, x, y, w, top, c.1);
        big(lcd, a, x, y + top, w, max, k, t, align, c);
        back(lcd, x, y + top + k, w, h - top - k, c.1);
    } else {
        let gap = 5;
        let k = (h - gap) / 2;
        big(lcd, a, x, y, w, max, k, t, align, c);
        back(lcd, x, y + k, w, gap, c.1);
        big(lcd, b, x, y + k + gap, w, max, k, t, align, c);
        back(lcd, x, y + 2 * k + gap, w, h - 2 * k - gap, c.1);
    }
}

// ---- what there is to say ----

fn mhz(hz: u32, digits: usize) -> Str {
    let mut s = Str::new();
    freq_text(&mut s, hz, digits);
    s
}

/// What is being typed or dialled, the channel's name, or the frequency.
#[inline(never)]
fn title(app: &app::App, snap: &Snapshot, i: usize) -> Str {
    let mut s = Str::new();
    let digit = |s: &mut Str, on: bool, v: usize| {
        if on {
            num(s, app.freq_input_digit(v) as u32, 1);
        } else {
            s.write_str("-").ok();
        }
    };
    let main = i == snap.master_index;
    if main && snap.freq_input_len > 0 {
        for k in 0..6 {
            if k == 3 {
                s.write_str(".").ok();
            }
            digit(&mut s, k < snap.freq_input_len, k);
        }
    } else if main && snap.channel_input_len > 0 {
        s.write_str("CH ").ok();
        for k in 0..3 {
            let first = 3usize.saturating_sub(snap.channel_input_len);
            digit(&mut s, k >= first, k.saturating_sub(first));
        }
    } else if main && snap.dtmf_dial_active {
        for k in 0..snap.dtmf_dial_len {
            let v = app.dtmf_dial_digit(k);
            s.write_str(ascii(&[*b"0123456789ABCD*#".get(v as usize).unwrap_or(&b'?')])).ok();
        }
    } else if app.side_is_channel_mode(i) && !app.side_name_str(i).is_empty() && app.channel_display_mode() != ChannelDisplayMode::Frequency {
        s.write_str(app.side_name_str(i)).ok();
    } else {
        freq_text(&mut s, snap.sides[i].hz, 3);
    }
    s
}
use super::ascii_str as ascii;

/// A frequency, channel or number to dial is half entered.
fn typing(snap: &Snapshot) -> bool {
    snap.freq_input_len > 0 || snap.channel_input_len > 0 || snap.dtmf_dial_active
}

/// The title's colour, which is another one while something is being typed.
fn ink(snap: &Snapshot) -> Rgb565 {
    let t = theme::t();
    if typing(snap) { t.warn } else { t.text }
}

/// `002`, or `VFO`.
fn number(side: &Side) -> Str {
    let mut s = Str::new();
    match side.channel {
        Some(n) => num(&mut s, n as u32 + 1, 3),
        None => { s.write_str("VFO").ok(); }
    }
    s
}

/// `A 002`, or `A VFO`.
fn tag(snap: &Snapshot, i: usize) -> Str {
    let mut s = Str::new();
    s.write_str(SIDES[i]).ok();
    s.write_str(" ").ok();
    s.write_str(number(&snap.sides[i]).as_str()).ok();
    s
}

fn clock(s: &mut Str, secs: u32) {
    num(s, secs / 60, 1);
    s.write_str(":").ok();
    num(s, secs % 60, 2);
}

/// How long you have been talking, or what else is on: the keylock, VOX, dual
/// watch, battery saving, or else the channel list in use.
#[inline(never)]
fn state(app: &app::App, snap: &Snapshot) -> (Str, Rgb565) {
    let t = theme::t();
    let mut s = Str::new();
    if snap.is_transmitting {
        s.write_str("TX ").ok();
        clock(&mut s, app.tx_elapsed_seconds());
        return (s, t.alert);
    }
    let (label, color) = if snap.key_locked {
        ("LOCK", t.warn)
    } else if snap.vox {
        ("VOX", t.ok)
    } else if snap.dual_standby {
        ("DW", t.dim)
    } else if snap.power_save {
        ("SAVE", t.dim)
    } else {
        (app.chan_mode_short(), t.dim)
    };
    s.write_str(label).ok();
    (s, color)
}

/// The battery's voltage, and its colour if it is low.
fn volts(app: &app::App, color: Rgb565) -> (Str, Rgb565) {
    let t = theme::t();
    let v = app.battery_voltage_cv() as u32 / 10;
    let mut s = Str::new();
    num(&mut s, v / 10, 1);
    s.write_str(".").ok();
    num(&mut s, v % 10, 1);
    s.write_str("V").ok();
    (s, match app.battery_bars() {
        0 | 1 => t.alert,
        2 => t.warn,
        _ => color,
    })
}

/// The signal in S-units.
fn reading(m: &MeterState) -> Str {
    let mut s = Str::new();
    if let Some(dbm) = m.dbm {
        s.write_str("S").ok();
        num(&mut s, app::s_meter_s_number_of(dbm) as u32, 1);
        let over = app::s_meter_over_s9_of(dbm);
        if over > 0 {
            s.write_str("+").ok();
            num(&mut s, over as u32, 1);
        }
    } else {
        s.write_str(if m.tx { "MIC" } else { "S--" }).ok();
    }
    s
}

fn power(side: &Side) -> &'static str {
    match side.power {
        Power::Low => "LOW",
        Power::Mid => "MID",
        Power::High => "HIGH",
    }
}

/// `+` or `-` for a repeater's shift, `R` while it is reversed.
fn shift(side: &Side) -> &'static str {
    match side.dir {
        _ if side.reversed => "R",
        1 => "+",
        2 => "-",
        _ => "",
    }
}

/// The same with how far, in MHz: `-0.600`.
fn shift_by(side: &Side) -> Str {
    let mut s = Str::new();
    s.write_str(shift(side)).ok();
    if side.dir != 0 && !side.reversed {
        freq_text(&mut s, side.offset, 3);
    }
    s
}

/// `100.0` or `023N`, or nothing.
#[inline(never)]
fn tone(s: &mut dyn core::fmt::Write, tone: SubAudio) {
    match tone {
        SubAudio::Ctcss(v) => {
            num(s, v as u32 / 10, 1);
            s.write_str(".").ok();
            num(s, v as u32 % 10, 1);
        }
        SubAudio::Dcs { code, inverted } => {
            for shift in [6, 3, 0] {
                num(s, (code as u32 >> shift) & 7, 1);
            }
            s.write_str(if inverted { "I" } else { "N" }).ok();
        }
        SubAudio::None => {}
    }
}

/// The receive tone, or the transmit one if there is only that, with a T before it.
fn tones(s: &mut dyn core::fmt::Write, side: &Side) {
    if side.rx_tone == SubAudio::None && side.tx_tone != SubAudio::None {
        s.write_str("T").ok();
        tone(s, side.tx_tone);
    } else {
        tone(s, side.rx_tone);
    }
}

/// Power, shift, tone and what isn't plain wide FM: `LOW + 100.0 N`.
#[inline(never)]
fn details(side: &Side) -> Str {
    let mut s = Str::new();
    s.write_str(power(side)).ok();
    let mut t: Str = Str::new();
    tones(&mut t, side);
    let modulation = match side.modulation {
        Modulation::Fm => "",
        Modulation::Am => "AM",
        Modulation::Usb => "USB",
        Modulation::Cw => "CW",
        Modulation::Cwf => "CWF",
    };
    for part in [shift(side), t.as_str(), modulation, if side.wide { "" } else { "N" }] {
        if !part.is_empty() {
            s.write_str(" ").ok();
            s.write_str(part).ok();
        }
    }
    s
}

fn tone_text(side: &Side) -> Str {
    let mut s = Str::new();
    tones(&mut s, side);
    s
}

/// `FM`, `FM N`, `AM` and so on.
fn mode(side: &Side) -> &'static str {
    match side.modulation {
        Modulation::Fm => if side.wide { "FM" } else { "FM N" },
        Modulation::Am => "AM",
        Modulation::Usb => "USB",
        _ => "CW",
    }
}

/// What goes with a title: the frequency, or under a frequency its channel.
fn under(v: &View, i: usize, title: &Str) -> Str {
    let side = &v.snap.sides[i];
    let hz = mhz(side.hz, 3);
    if *title == hz { number(side) } else { hz }
}

/// Whether `state` has something to say that isn't always so.
fn urgent(snap: &Snapshot) -> bool {
    snap.is_transmitting || snap.key_locked || snap.vox
}

/// The frequency, or while one is being typed, that.
fn tuned(app: &app::App, v: &View, i: usize) -> Str {
    if i == v.main() && v.snap.freq_input_len > 0 { title(app, &v.snap, i) } else { mhz(v.snap.sides[i].hz, 3) }
}

/// Time since a side was last heard: minutes and seconds, then hours and minutes.
fn ago(v: &View, i: usize) -> Str {
    let mut s = Str::new();
    match v.heard[i].map(|at| v.now.wrapping_sub(at)) {
        Some(n) if n < 3600 => clock(&mut s, n),
        Some(n) if n < 360_000 => {
            clock(&mut s, n / 60);
            s.write_str("H").ok();
        }
        _ => { s.write_str("-:--").ok(); }
    }
    s
}

/// A wave from -256 to 256, `a` in 4096ths of a turn.
#[cfg(any(feature = "ui-topo", feature = "ui-blueprint", feature = "ui-dusk"))]
fn wave(a: i32) -> i32 {
    let half = a & 2047;
    let v = half * (2048 - half) >> 12;
    if a & 2048 != 0 { -v } else { v }
}

/// A box with round corners.
#[allow(dead_code)]
#[inline(never)]
fn round(lcd: &mut impl Lcd, x: i32, y: i32, w: i32, h: i32, color: Rgb565) {
    for (k, inset) in [4, 2, 1, 1].into_iter().enumerate() {
        let k = k as i32;
        fill(lcd, x + inset, y + k, w - 2 * inset, 1, color);
        fill(lcd, x + inset, y + h - 1 - k, w - 2 * inset, 1, color);
    }
    fill(lcd, x, y + 4, w, h - 8, color);
}
