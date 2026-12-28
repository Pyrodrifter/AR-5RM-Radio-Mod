#[cfg(feature = "ar5rm-nrf")]
pub(crate) mod anim;
pub(crate) mod boot;
pub(crate) mod cps;
mod backdrop;
mod icons;
mod launcher;
pub(crate) mod fonts;
// The menus, mode, scan and home screens. The `ui-*` features swap in another
// UI's; without one they are the current UI's.
#[cfg_attr(any(feature = "ui-original", feature = "ui-rounded", feature = "ui-clean", feature = "ui-kestrel"), path = "looks/list.rs")]
#[cfg_attr(feature = "ui-yetifeng", path = "looks/yetifeng/list.rs")]
#[cfg_attr(feature = "ui-face", path = "looks/faces/list.rs")]
mod list;
#[cfg_attr(any(feature = "ui-original", feature = "ui-rounded", feature = "ui-clean", feature = "ui-yetifeng", feature = "ui-kestrel"), path = "looks/modes.rs")]
mod modes;
#[cfg_attr(any(feature = "ui-original", feature = "ui-rounded", feature = "ui-clean"), path = "looks/scan.rs")]
#[cfg_attr(feature = "ui-yetifeng", path = "looks/yetifeng/scan.rs")]
#[cfg_attr(feature = "ui-kestrel", path = "looks/kestrel/scan.rs")]
mod scan;
#[cfg_attr(feature = "ui-original", path = "looks/original/standby.rs")]
#[cfg_attr(feature = "ui-clean", path = "looks/clean/standby.rs")]
#[cfg_attr(feature = "ui-yetifeng", path = "looks/yetifeng/standby.rs")]
#[cfg_attr(feature = "ui-kestrel", path = "looks/kestrel/standby.rs")]
#[cfg_attr(any(feature = "ui-face", feature = "ui-rounded"), path = "looks/faces/standby.rs")]
mod standby;
#[cfg(any(feature = "ui-original", feature = "ui-rounded", feature = "ui-clean", feature = "ui-kestrel"))]
#[cfg_attr(feature = "ui-original", path = "looks/original/list_style.rs")]
#[cfg_attr(feature = "ui-rounded", path = "looks/rounded/list_style.rs")]
#[cfg_attr(feature = "ui-clean", path = "looks/clean/list_style.rs")]
#[cfg_attr(feature = "ui-kestrel", path = "looks/kestrel/list_style.rs")]
mod list_style;
#[cfg(any(feature = "ui-original", feature = "ui-rounded", feature = "ui-clean", feature = "ui-yetifeng", feature = "ui-kestrel"))]
#[cfg_attr(any(feature = "ui-original", feature = "ui-rounded", feature = "ui-clean"), path = "looks/range.rs")]
#[cfg_attr(feature = "ui-yetifeng", path = "looks/yetifeng/range.rs")]
#[cfg_attr(feature = "ui-kestrel", path = "looks/kestrel/range.rs")]
mod range;
#[cfg(any(feature = "ui-yetifeng", feature = "ui-kestrel"))]
#[cfg_attr(feature = "ui-yetifeng", path = "looks/yetifeng/font.rs")]
#[cfg_attr(feature = "ui-kestrel", path = "looks/kestrel/font.rs")]
mod font;
pub(crate) mod theme;

pub(crate) use list::{draw_list, Cache, ListSource};

use crate::app;
use crate::device::display::Display;
#[cfg(feature = "ar5rm-nrf")]
use crate::device::{radio::BOOT_TUNE_PERIOD_MS, storage::Storage};
use cortex_m::peripheral::SYST;
#[cfg(feature = "ar5rm-nrf")]
use cortex_m::peripheral::syst::SystClkSource;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;

pub(crate) const SCREEN_W: i32 = crate::drivers::st7735::WIDTH as i32;
pub(crate) const SCREEN_H: i32 = crate::drivers::st7735::HEIGHT as i32;

#[cfg_attr(feature = "ar5rm-nrf", cold, inline(never))]
pub(crate) fn draw_boot_logo(
    display: &mut Display<'_>,
    app: &mut app::App<'_>,
    _step: i32,
) -> bool {
    let lcd = display.as_draw_target();
    let mut read = |addr, buf: &mut [u8]| app.storage_mut().read_raw(addr, buf);
    if _step == 0 {
        backdrop::draw_image(lcd, &mut read, 0, SCREEN_H, false);
    }
    #[cfg(feature = "ar5rm-nrf")]
    if _step != 0 || backdrop::is_carrier_lock(&mut read) {
        backdrop::draw_carrier_step(lcd, &mut read, _step);
        return true;
    }
    false
}

/// Draws the first frame of the startup animation, if the CPS has loaded one.
#[cfg(feature = "ar5rm-nrf")]
#[cold]
#[inline(never)]
pub(crate) fn start_animation(display: &mut Display<'_>, storage: &mut Storage<'_>) -> Option<anim::Player> {
    let mut header = [0u8; 8];
    storage.read_raw(anim::HEADER, &mut header);
    let mut player = anim::Player::new(&header)?;
    while player.draw_line(display.as_draw_target(), &mut |addr, buf| storage.read_raw(addr, buf)) {}
    Some(player)
}

/// Takes one `BOOT_TUNE_PERIOD_MS`, and goes on with the animation in it until
/// `player` is empty. The clock runs on while lines are drawn, so the tune
/// keeps its beat.
#[cfg(feature = "ar5rm-nrf")]
#[cold]
#[inline(never)]
pub(crate) fn animate(
    display: &mut Display<'_>,
    storage: &mut Storage<'_>,
    player: &mut Option<anim::Player>,
    syst: &mut SYST,
) {
    syst.set_clock_source(SystClkSource::Core);
    syst.set_reload(crate::hal::clock::SCLK_HZ / 100 - 1);
    syst.clear_current();
    syst.enable_counter();
    for _ in 0..BOOT_TUNE_PERIOD_MS / 10 {
        while !syst.has_wrapped() {
            if let Some(player) = player {
                player.draw_line(display.as_draw_target(), &mut |addr, buf| storage.read_raw(addr, buf));
            }
        }
        if player.as_mut().is_some_and(|player| !player.tick()) {
            *player = None;
        }
    }
    syst.disable_counter();
}

pub(crate) fn clear_strip<D>(lcd: &mut D, y: i32, h: i32)
where
    D: DrawTarget<Color = Rgb565>,
{
    list::fill(lcd, 0, y, SCREEN_W, h, theme::t().bg);
}

/// Text for the screen, or nothing if it isn't ASCII, which is all the fonts draw.
/// Saves the 600 bytes of flash a full UTF-8 check costs.
pub fn ascii_str(bytes: &[u8]) -> &str {
    if bytes.is_ascii() {
        // SAFETY: ASCII is always valid UTF-8.
        unsafe { core::str::from_utf8_unchecked(bytes) }
    } else {
        ""
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct TextBuf<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> TextBuf<N> {
    pub fn new() -> Self {
        TextBuf {
            buf: [0; N],
            len: 0,
        }
    }

    pub fn as_str(&self) -> &str {
        ascii_str(&self.buf[..self.len])
    }
}

/// One copy for every `TextBuf` size.
#[inline(never)]
fn append(buf: &mut [u8], len: &mut usize, text: &[u8]) {
    for &b in text {
        if let Some(slot) = buf.get_mut(*len) {
            *slot = b;
            *len += 1;
        }
    }
}

impl<const N: usize> core::fmt::Write for TextBuf<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        append(&mut self.buf, &mut self.len, s.as_bytes());
        Ok(())
    }

    /// Nothing formats into this: `num` does the numbers. The default pulls in
    /// `core::fmt`'s machinery through the vtable.
    fn write_fmt(&mut self, _: core::fmt::Arguments<'_>) -> core::fmt::Result {
        Ok(())
    }
}

/// `v` in decimal, zero-padded to `width`. Much smaller than `write!`.
#[inline(never)]
pub(crate) fn num(w: &mut dyn core::fmt::Write, mut v: u32, width: usize) {
    let mut d = [b'0'; 10];
    let mut n = 0;
    while v > 0 || n < width.max(1) {
        d[9 - n] = b'0' + (v % 10) as u8;
        v /= 10;
        n += 1;
    }
    w.write_str(unsafe { core::str::from_utf8_unchecked(&d[10 - n..]) }).ok();
}

/// `MHz.` then `digits` (1..=5) of the fraction, e.g. 146.52000.
pub(crate) fn freq_text(w: &mut dyn core::fmt::Write, hz: u32, digits: usize) {
    num(w, hz / 1_000_000, 1);
    w.write_str(".").ok();
    num(w, hz % 1_000_000 / [100_000, 10_000, 1000, 100, 10][digits - 1], digits);
}

pub struct UiState {
    last_mode: Option<app::Mode>,
    standby: standby::Cache,
    list: list::Cache,
    scan: scan::Cache,
    range: modes::RangeCache,
}

impl UiState {
    pub fn new() -> Self {
        UiState {
            last_mode: None,
            standby: standby::Cache::new(),
            list: list::Cache::new(),
            scan: scan::Cache::new(),
            range: modes::RangeCache::new(),
        }
    }
}

#[allow(dead_code)]
fn draw_stack_probe<D>(lcd: &mut D)
where
    D: DrawTarget<Color = Rgb565>,
{
    use core::fmt::Write;
    use crate::ui::fonts::FONT_6X10;
    use crate::ui::fonts::MonoTextStyle;
    use crate::ui::fonts::Text;

    let (used, free) = crate::hal::stackprobe::high_water();
    let mut t: TextBuf<16> = TextBuf::new();
    let _ = t.write_str("U");
    num(&mut t, used as u32, 1);
    let _ = t.write_str(" F");
    num(&mut t, free as u32, 1);

    let y = SCREEN_H - 10;
    clear_strip(lcd, y, 10);
    Text::new(
        t.as_str(),
        Point::new(1, y + 8),
        MonoTextStyle::new(&FONT_6X10, Rgb565::new(31, 63, 0)),
    )
    .draw(lcd)
    .ok();
}

#[inline(never)]
pub fn draw(
    display: &mut Display<'_>,
    app: &mut app::App<'_>,
    state: &mut UiState,
    syst: &mut SYST,
) {
    let lcd = display.as_draw_target();
    let mode = app.mode();
    // A new theme repaints everything, like a mode change does.
    let index = app.settings().theme;
    #[cfg(any(feature = "ui-face", feature = "ui-rounded"))]
    state.standby.listen(app);
    if theme::load(index, &mut |addr, buf| app.storage_mut().read_raw(addr, buf))
        || state.last_mode != Some(mode)
    {
        #[cfg(not(any(feature = "ui-face", feature = "ui-rounded")))]
        {
            state.standby = standby::Cache::new();
        }
        #[cfg(any(feature = "ui-face", feature = "ui-rounded"))]
        state.standby.forget();
        state.list = list::Cache::new();
        state.scan = scan::Cache::new();
        state.range = modes::RangeCache::new();
    }
    state.last_mode = Some(mode);
    match mode {
        app::Mode::AppMenu => {
            launcher::draw_app_menu(lcd, app, &mut state.list)
        }
        app::Mode::Scan => scan::draw_scan(lcd, app, &mut state.scan),
        app::Mode::ModeMenu => {
            modes::draw_menu(lcd, app, &mut state.list)
        }
        app::Mode::RangeInput => {
            modes::draw_range(lcd, app, &mut state.range)
        }
        app::Mode::External(_) => app::overlay::draw(lcd, app, syst),
        _ => standby::draw_standby(lcd, app, &mut state.standby),
    };
}
