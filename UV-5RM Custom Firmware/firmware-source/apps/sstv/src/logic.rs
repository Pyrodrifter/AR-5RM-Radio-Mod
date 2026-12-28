//! SSTV: sends the picture the CPS put in this app's slot, as slow-scan television in
//! Robot 36 color. A phone or PC with an SSTV decoder shows it.
//!
//! A picture takes 37 seconds. Tones change every 550 us, far faster than the main
//! loop runs, so the app keeps the processor to itself while it sends. It watches the
//! PTT key the whole time, and pressing it stops the transmission.

use app_theme::pal;
use bf5rh_abi::{Api, AppEvent, AppResult};

#[cfg(target_os = "none")]
#[path = "../../rf_bus.rs"]
mod bus;

#[cfg(not(target_os = "none"))]
mod bus {
    pub fn write(addr: u8, value: u16) {
        crate::sim_rf_write(addr, value);
    }
    pub fn read(addr: u8) -> u16 {
        crate::sim_rf_read(addr)
    }
}

const SINGLE: u8 = 2;
const REPEAT: u8 = 4;
const MENU: u8 = 12;
const EXIT: u8 = 13;
const UP: u8 = 14;
const DOWN: u8 = 15;

const TALL: bool = cfg!(uv21r);
const W: i16 = if TALL { 128 } else { 160 };
const H: i16 = if TALL { 160 } else { 128 };

// The picture, as the CPS writes it 8 KB into the app's own slot: a header, then
// 160x120 brightness, then 40x60 red and 40x60 blue difference.
const SLOT_BASE: u32 = 0x14_C000;
const SLOT_BYTES: u32 = 0x8000;
const SLOT_COUNT: u32 = 9;
const PICTURE_AT: u32 = 0x2000;
const HEADER: usize = 32;
const PIC_W: usize = 160;
const PIC_H: usize = 120;
const CHROMA_W: usize = 40;
const CHROMA_H: usize = 60;
const LUMA_BYTES: usize = PIC_W * PIC_H;
const CHROMA_BYTES: usize = CHROMA_W * CHROMA_H;
const BODY: usize = LUMA_BYTES + 2 * CHROMA_BYTES;
const TITLE: usize = 16;

// Robot 36: 240 lines of 150 ms. Times in microseconds.
const LINES: usize = 240;
const LINE_US: u32 = 150_000;
const PORCH_AT: u32 = 9_000;
const LUMA_AT: u32 = 12_000;
const LUMA_US: u32 = 88_000 / PIC_W as u32;
const SEPARATOR_AT: u32 = 100_000;
const PORCH2_AT: u32 = 104_500;
const CHROMA_AT: u32 = 106_000;
const CHROMA_US: u32 = 44_000 / CHROMA_W as u32;
const VIS: u8 = 8;

const R_STATE: u8 = 0x30;
const R_GAIN: u8 = 0x70;
const R_TONE: u8 = 0x71;
const R_FILTER: u8 = 0x2B;
/// As the firmware sets them for its own transmitted tones.
const TONE_ON: u16 = 0x8000 | (60 << 8);
const STATE_TX_TONE: u16 = 0xC3FA;

const LOW_POWER: u8 = 1;
const TRIM_MAX: i16 = 300;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Empty,
    Picture,
    Confirm,
    Result,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Sent,
    Stopped,
    Blocked,
}

struct State {
    page: Page,
    outcome: Outcome,
    base: u32,
    title: [u8; TITLE],
    /// Line speed correction in hundredths of a percent, against a slanted picture.
    /// One step moves the last line by about 4% of the picture's width.
    trim: i16,
    luma: [u8; PIC_W],
    chroma: [u8; CHROMA_W],
    dirty: bool,
}

static mut STATE: State = State {
    page: Page::Empty,
    outcome: Outcome::Sent,
    base: 0,
    title: [0; TITLE],
    trim: 0,
    luma: [0; PIC_W],
    chroma: [0; CHROMA_W],
    dirty: true,
};

pub fn entry(api: &Api, event: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match event {
        AppEvent::Enter => {
            s.dirty = true;
            s.page = if find_picture(api, s) { Page::Picture } else { Page::Empty };
            listen(api);
        }
        AppEvent::Key { id, kind } => return key(api, s, id, kind),
        AppEvent::Draw if s.dirty => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

/// Receives on the home screen's frequency, so you hear whether it is in use.
fn listen(api: &Api) {
    let hz = (api.get_master_freq)();
    (api.set_monitor)(false);
    (api.set_modulation)(0);
    (api.set_bandwidth)((api.get_master_wide)());
    (api.set_subaudio_rx)(0);
    (api.set_sql_level)((api.settings_get)(0).clamp(1, 9) as u8);
    (api.set_rx_freq)(hz);
    (api.set_tx_freq)(hz);
    (api.enter_rx)();
}

fn key(api: &Api, s: &mut State, id: u8, kind: u8) -> AppResult {
    if kind != SINGLE && !(kind == REPEAT && matches!(id, UP | DOWN)) {
        return AppResult::Continue;
    }
    match (s.page, id) {
        (Page::Picture, MENU) => s.page = Page::Confirm,
        (Page::Confirm, MENU) => {
            s.outcome = send(api, s);
            s.page = Page::Result;
            listen(api);
        }
        // Holding the key goes ten times as fast.
        (Page::Confirm, UP) => s.trim = (s.trim + if kind == REPEAT { 10 } else { 1 }).min(TRIM_MAX),
        (Page::Confirm, DOWN) => s.trim = (s.trim - if kind == REPEAT { 10 } else { 1 }).max(-TRIM_MAX),
        (Page::Confirm, EXIT) | (Page::Result, EXIT | MENU) => s.page = Page::Picture,
        (_, EXIT) => return AppResult::Exit,
        _ => return AppResult::Continue,
    }
    s.dirty = true;
    AppResult::Continue
}

// ---- the picture ----

fn crc16(mut crc: u16, bytes: &[u8]) -> u16 {
    for &byte in bytes {
        crc ^= u16::from(byte) << 8;
        for _ in 0..8 {
            crc = (crc << 1) ^ if crc & 0x8000 != 0 { 0x1021 } else { 0 };
        }
    }
    crc
}

fn find_picture(api: &Api, s: &mut State) -> bool {
    for slot in 0..SLOT_COUNT {
        let base = SLOT_BASE + slot * SLOT_BYTES;
        let mut head = [0u8; HEADER];
        if !(api.nor_read)(base, head.as_mut_ptr(), 20) || &head[..4] != b"OVL1" || &head[12..17] != b"SSTV\0" {
            continue;
        }
        s.base = base + PICTURE_AT;
        if !(api.nor_read)(s.base, head.as_mut_ptr(), HEADER as u32) || &head[..4] != b"SST1" {
            return false;
        }
        let mut crc = 0;
        for row in 0..BODY / PIC_W {
            (api.nor_read)(s.base + (HEADER + row * PIC_W) as u32, s.luma.as_mut_ptr(), PIC_W as u32);
            crc = crc16(crc, &s.luma);
        }
        if crc != u16::from_le_bytes([head[6], head[7]]) {
            return false;
        }
        s.trim = i16::from_le_bytes([head[4], head[5]]).clamp(-TRIM_MAX, TRIM_MAX);
        s.title.copy_from_slice(&head[8..8 + TITLE]);
        return true;
    }
    false
}

fn read_luma(api: &Api, s: &mut State, row: usize) {
    (api.nor_read)(s.base + (HEADER + row * PIC_W) as u32, s.luma.as_mut_ptr(), PIC_W as u32);
}

fn read_chroma(api: &Api, s: &mut State, row: usize, blue: bool) {
    let at = HEADER + LUMA_BYTES + if blue { CHROMA_BYTES } else { 0 } + row * CHROMA_W;
    (api.nor_read)(s.base + at as u32, s.chroma.as_mut_ptr(), CHROMA_W as u32);
}

// ---- time ----

/// The processor's cycle counter, which times a tone to well under a microsecond. If
/// it doesn't run, and on the PC, the firmware's 100 us clock stands in for it.
struct Clock {
    fast: bool,
    /// Counts in 100 us.
    rate: u32,
}

impl Clock {
    #[cfg(target_os = "none")]
    fn new(api: &Api) -> Clock {
        const DEMCR: *mut u32 = 0xE000_EDFC as *mut u32;
        const DWT_CTRL: *mut u32 = 0xE000_1000 as *mut u32;
        unsafe {
            DEMCR.write_volatile(DEMCR.read_volatile() | 1 << 24);
            DWT_CTRL.write_volatile(DWT_CTRL.read_volatile() | 1);
        }
        let edge = || {
            let t = (api.uptime_100us)();
            while (api.uptime_100us)() == t {}
            (t, cycles())
        };
        let (t0, c0) = edge();
        while (api.uptime_100us)().wrapping_sub(t0) < 200 {}
        let (t1, c1) = edge();
        let ticks = t1.wrapping_sub(t0);
        let rate = (c1.wrapping_sub(c0) + ticks / 2) / ticks;
        // 108 MHz on the AR-5RM and UV-21R, 120 MHz on the UV-5RM.
        if (5_000..20_000).contains(&rate) {
            Clock { fast: true, rate }
        } else {
            Clock { fast: false, rate: 1 }
        }
    }

    #[cfg(not(target_os = "none"))]
    fn new(_: &Api) -> Clock {
        Clock { fast: false, rate: 1 }
    }

    fn now(&self, api: &Api) -> u32 {
        if self.fast {
            cycles()
        } else {
            (api.uptime_100us)()
        }
    }
}

#[cfg(target_os = "none")]
fn cycles() -> u32 {
    unsafe { (0xE000_1004 as *const u32).read_volatile() }
}
#[cfg(not(target_os = "none"))]
fn cycles() -> u32 {
    0
}

#[cfg(target_os = "none")]
fn ptt_down() -> bool {
    // PA10, low while pressed, on both radios.
    unsafe { (0x4800_0010 as *const u32).read_volatile() & 1 << 10 == 0 }
}
#[cfg(not(target_os = "none"))]
fn ptt_down() -> bool {
    // The PC's stand-in for the key, on an address the RF chip doesn't have.
    bus::read(0x7F) == 1
}

/// The radio's switch is off. It stays powered until the main loop sees that, which it
/// can't while an app sends. Read many times over, so that a spike doesn't count.
#[cfg(target_os = "none")]
fn switched_off() -> bool {
    let (port, pin) = if cfg!(any(uv21r, uv25)) { (0x4800_0010, 15) } else { (0x4800_0410, 0) };
    (0..200).all(|_| unsafe { (port as *const u32).read_volatile() } >> pin & 1 != 0)
}
#[cfg(not(target_os = "none"))]
fn switched_off() -> bool {
    false
}

// ---- sending ----

struct Sender<'a> {
    api: &'a Api,
    clock: Clock,
    /// Counts per 100 us with the speed correction, times 10000.
    scale: u32,
    /// When the current line began.
    start: u32,
}

impl Sender<'_> {
    /// Counts in `us` microseconds. At most a line at a time, so it fits 32 bits.
    fn counts(&self, us: u32) -> u32 {
        (u64::from(us) * u64::from(self.scale) / 1_000_000) as u32
    }

    /// Waits until `us` after the start of the line, then changes the tone. False if
    /// PTT was pressed or the radio switched off.
    fn tone_at(&self, us: u32, word: u16) -> bool {
        let due = self.start.wrapping_add(self.counts(us));
        // The firmware's clock has to be read every six seconds, or it falls behind.
        let _ = (self.api.uptime_100us)();
        while (self.clock.now(self.api).wrapping_sub(due) as i32) < 0 {
            if ptt_down() || switched_off() {
                return false;
            }
        }
        bus::write(R_TONE, word);
        true
    }

    /// Begins the next line `us` after this one began.
    fn advance(&mut self, us: u32) {
        self.start = self.start.wrapping_add(self.counts(us));
    }

    fn header(&mut self) -> bool {
        // A leader, a break, a leader, then the mode number at 30 ms a bit.
        let mut parity = false;
        let mut at = 300_000;
        if !(self.tone_at(0, word(1900))
            && self.tone_at(at, word(1200))
            && self.tone_at(at + 10_000, word(1900))
            && self.tone_at(at + 310_000, word(1200)))
        {
            return false;
        }
        at += 340_000;
        for bit in 0..8 {
            let one = if bit < 7 { VIS >> bit & 1 != 0 } else { parity };
            parity ^= one;
            if !self.tone_at(at, word(if one { 1100 } else { 1300 })) {
                return false;
            }
            at += 30_000;
        }
        if !self.tone_at(at, word(1200)) {
            return false;
        }
        self.advance(at + 30_000);
        true
    }

    fn line(&mut self, s: &mut State, n: usize) -> bool {
        if !self.tone_at(0, word(1200)) {
            return false;
        }
        // The 9 ms sync leaves plenty of time for the flash chip and the screen.
        let blue = n & 1 != 0;
        if !blue {
            read_luma(self.api, s, n / 2);
        }
        read_chroma(self.api, s, n / 4, blue);
        progress(self.api, n);
        if !self.tone_at(PORCH_AT, word(1500)) {
            return false;
        }
        for (x, &v) in s.luma.iter().enumerate() {
            if !self.tone_at(LUMA_AT + x as u32 * LUMA_US, level(v)) {
                return false;
            }
        }
        // The separator says which color follows.
        if !self.tone_at(SEPARATOR_AT, word(if blue { 2300 } else { 1500 }))
            || !self.tone_at(PORCH2_AT, word(1900))
        {
            return false;
        }
        for (x, &v) in s.chroma.iter().enumerate() {
            if !self.tone_at(CHROMA_AT + x as u32 * CHROMA_US, level(v)) {
                return false;
            }
        }
        self.advance(LINE_US);
        true
    }
}

/// The RF chip's number for a tone, as in the firmware's driver.
const fn word(hz: u32) -> u16 {
    (hz * 1_032_444 / 100_000) as u16
}

/// 1500 Hz for 0 up to 2300 Hz for 255.
fn level(v: u8) -> u16 {
    word(1500) + ((u32::from(v) * 8260 + 127) / 255) as u16
}

fn send(api: &Api, s: &mut State) -> Outcome {
    let clock = Clock::new(api);
    (api.set_backlight_hold)(true);
    sending_screen(api, s);
    (api.set_power)(LOW_POWER);
    (api.set_subaudio_tx)(0);
    (api.set_tx_enabled)(true);
    (api.set_ptt)(true);
    let keyed = (api.tx_state)() & 1 != 0;
    let mut outcome = Outcome::Blocked;
    if keyed {
        let filter = bus::read(R_FILTER);
        // Sends the tones flat, without the voice filters.
        bus::write(R_FILTER, filter | 0b111);
        bus::write(R_TONE, word(1900));
        bus::write(R_GAIN, TONE_ON);
        bus::write(R_STATE, 0);
        bus::write(R_STATE, STATE_TX_TONE);
        (api.delay_ms)(200);
        let mut sender = Sender { api, scale: clock.rate * (10_000 + i32::from(s.trim)) as u32, start: clock.now(api), clock };
        let mut going = sender.header();
        let mut n = 0;
        while going && n < LINES {
            going = sender.line(s, n);
            n += 1;
        }
        // The last pixel lasts its full time before the carrier drops.
        going = going && sender.tone_at(0, word(1500));
        outcome = if going { Outcome::Sent } else { Outcome::Stopped };
        bus::write(R_TONE, 0);
        bus::write(R_GAIN, 0);
        bus::write(R_FILTER, filter);
    }
    (api.set_ptt)(false);
    (api.set_tx_enabled)(false);
    (api.set_backlight_hold)(false);
    outcome
}

// ---- the screen ----

fn text(api: &Api, x: i16, y: i16, value: &[u8], fg: u16, bg: u16) {
    (api.draw_text)(x, y, value.as_ptr(), value.len() as u16, fg, bg, 1);
}

fn until_zero(bytes: &[u8]) -> &[u8] {
    &bytes[..bytes.iter().position(|b| !(32..127).contains(b)).unwrap_or(bytes.len())]
}

fn frequency(api: &Api, x: i16, y: i16, fg: u16, bg: u16) {
    let mut f = [0u8; 16];
    let len = (api.fmt_freq)((api.get_master_freq)(), f.as_mut_ptr()) as usize;
    text(api, x, y, &f[..len], fg, bg);
}

const BAR_X: i16 = 8;
const BAR_Y: i16 = if TALL { 96 } else { 78 };
const BAR_STEPS: i16 = W - 16;

fn progress(api: &Api, line: usize) {
    let done = (line * BAR_STEPS as usize / LINES) as i16;
    (api.fill_rect)(BAR_X + done, BAR_Y, 1, 8, pal().alert);
}

fn sending_screen(api: &Api, s: &State) {
    let p = pal();
    (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
    app_theme::title(api, b"SSTV", b"37 S");
    text(api, 8, 24, b"SENDING", p.alert, p.bg);
    text(api, 8, 38, until_zero(&s.title), p.text, p.bg);
    frequency(api, 8, 52, p.text, p.bg);
    (api.fill_rect)(BAR_X, BAR_Y, BAR_STEPS as u16, 8, p.card_hi);
    text(api, 8, H - 14, b"PTT STOPS IT", p.dim, p.bg);
}

fn clamp5(v: i32, shift: u32, max: u16) -> u16 {
    (v.clamp(0, 255) as u16 >> (8 - shift)) & max
}

/// Draws the picture: full size on the AR-5RM, four fifths on the UV-21R.
fn show_picture(api: &Api, s: &mut State, top: i16) {
    let mut out = [0u16; W as usize];
    let rows = if TALL { PIC_H * 4 / 5 } else { PIC_H };
    let mut red = [0u8; CHROMA_W];
    for y in 0..rows {
        let row = if TALL { y * 5 / 4 } else { y };
        read_luma(api, s, row);
        read_chroma(api, s, row / 2, false);
        red.copy_from_slice(&s.chroma);
        read_chroma(api, s, row / 2, true);
        for (x, px) in out.iter_mut().enumerate() {
            let col = if TALL { x * 5 / 4 } else { x };
            let l = (i32::from(s.luma[col]) - 16) * 298;
            let cr = i32::from(red[col / 4]) - 128;
            let cb = i32::from(s.chroma[col / 4]) - 128;
            let r = (l + 409 * cr + 128) >> 8;
            let g = (l - 100 * cb - 208 * cr + 128) >> 8;
            let b = (l + 516 * cb + 128) >> 8;
            *px = clamp5(r, 5, 31) << 11 | clamp5(g, 6, 63) << 5 | clamp5(b, 5, 31);
        }
        (api.blit)(0, top + y as i16, W as u16, 1, out.as_ptr());
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    s.dirty = false;
    if s.page == Page::Picture {
        if TALL {
            (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
            app_theme::title(api, b"SSTV", b"");
            show_picture(api, s, 16);
            text(api, 8, 116, until_zero(&s.title), p.text, p.bg);
            text(api, 8, 132, b"MENU SEND", p.dim, p.bg);
        } else {
            show_picture(api, s, 0);
            // A strip under the picture, in the small font.
            let y = PIC_H as i16;
            (api.fill_rect)(0, y, W as u16, 8, p.bg);
            (api.draw_text)(4, y, b"MENU SEND".as_ptr(), 9, p.accent, p.bg, 0);
            let title = until_zero(&s.title);
            (api.draw_text)(W - 4 - title.len() as i16 * 5, y, title.as_ptr(), title.len() as u16, p.dim, p.bg, 0);
        }
        return;
    }
    (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
    app_theme::title(api, b"SSTV", b"");
    match s.page {
        Page::Confirm => {
            text(api, 8, 22, b"SEND THIS PICTURE?", p.text, p.bg);
            frequency(api, 8, 38, p.accent, p.bg);
            text(api, 8, 52, b"LOW POWER, 37 S", p.text, p.bg);
            let trim = s.trim.unsigned_abs();
            let digit = |v: u16| b'0' + (v % 10) as u8;
            let shown = [if s.trim < 0 { b'-' } else { b'+' }, digit(trim / 100), b'.', digit(trim / 10), digit(trim), b'%'];
            text(api, 8, 70, b"SLANT", p.dim, p.bg);
            text(api, 44, 70, &shown, p.text, p.bg);
            text(api, 86, 70, b"UP/DN", p.dim, p.bg);
            if (api.squelch_open)() {
                text(api, 8, 86, b"CHANNEL IN USE", p.warn, p.bg);
            }
            text(api, 8, H - 28, b"MENU SEND", p.accent, p.bg);
            text(api, 8, H - 14, b"EXIT BACK", p.dim, p.bg);
        }
        Page::Result => {
            match s.outcome {
                Outcome::Sent => text(api, 8, 40, b"PICTURE SENT", p.ok, p.bg),
                Outcome::Stopped => text(api, 8, 40, b"STOPPED", p.warn, p.bg),
                Outcome::Blocked => {
                    text(api, 8, 32, b"TX PROHIBITED", p.alert, p.bg);
                    text(api, 8, 48, b"IN SETTINGS, SET", p.dim, p.bg);
                    text(api, 8, 60, b"TXINH TO OFF", p.dim, p.bg);
                }
            }
            text(api, 8, H - 14, b"EXIT BACK", p.dim, p.bg);
        }
        _ => {
            text(api, 8, 40, b"NO PICTURE YET", p.text, p.bg);
            text(api, 8, 56, b"SEND ONE HERE FROM", p.dim, p.bg);
            text(api, 8, 68, b"THE CPS ON YOUR PC", p.dim, p.bg);
            text(api, 8, H - 14, b"EXIT CLOSE", p.dim, p.bg);
        }
    }
}
