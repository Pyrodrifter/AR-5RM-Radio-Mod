//! What DIGITAL's sending pages do alike: pick a mode, look at what will be sent, press
//! MENU twice, and see how it went. Nothing is sent without that second press. These are
//! ham radio modes, so they work on the US ham bands from 2 meters to 70 cm only.

use app_theme::pal;
use bf5rh_abi::{Api, AppEvent, AppResult};

use crate::logic::{self as mode, station::Station, tones};

const PRESS: u8 = 0;
const SINGLE: u8 = 2;
const POUND: u8 = 11;
const MENU: u8 = 12;
const EXIT: u8 = 13;
const UP: u8 = 14;
const DOWN: u8 = 15;

const TALL: bool = cfg!(uv21r);
const W: i16 = if TALL { 128 } else { 160 };
const H: i16 = if TALL { 160 } else { 128 };

pub struct Item {
    pub name: &'static [u8],
    pub about: &'static [u8],
    /// It must start on a multiple of this many seconds, or 0 for any time.
    pub slot: u32,
    /// With several to send, how many of those to leave to others after each.
    pub free: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Pick,
    Confirm,
    Waiting,
}

struct State {
    page: Page,
    sel: usize,
    station: Station,
    /// When 0 was pressed, at the start of an even minute.
    clock: Option<u32>,
    left: u8,
    many: bool,
    /// Slots still to leave free.
    free: u32,
    secs: u32,
    note: &'static [u8],
    bad: bool,
    dirty: bool,
}

static mut STATE: State = State {
    page: Page::Pick,
    sel: 0,
    station: Station::new(),
    clock: None,
    left: 0,
    many: false,
    free: 0,
    secs: 0,
    note: b"",
    bad: false,
    dirty: true,
};

pub fn run(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.station.load(api);
            tones::listen(api);
        }
        AppEvent::Key { id, kind } => return key(api, s, id, kind),
        AppEvent::Tick { .. } if s.page == Page::Waiting => wait(api, s),
        AppEvent::Draw if s.dirty => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn say(s: &mut State, note: &'static [u8], bad: bool) {
    s.note = note;
    s.bad = bad;
    s.dirty = true;
}

fn on_ham_band(hz: u32) -> bool {
    matches!(hz, 144_000_000..=148_000_000 | 222_000_000..=225_000_000 | 420_000_000..=450_000_000)
}

fn key(api: &Api, s: &mut State, id: u8, kind: u8) -> AppResult {
    if s.page == Page::Waiting {
        if kind == SINGLE {
            s.page = Page::Pick;
            (api.set_backlight_hold)(false);
            say(s, b"STOPPED", false);
        }
        return AppResult::Continue;
    }
    let item = &mode::ITEMS[s.sel];
    let n = mode::ITEMS.len();
    match (s.page, id, kind) {
        // On the way down, so that it is on time.
        (_, 0, PRESS) if item.slot != 0 => {
            s.clock = Some((api.uptime_100us)());
            say(s, b"CLOCK SET", false);
        }
        (_, POUND, SINGLE) if item.slot != 0 => {
            s.many = !s.many;
            s.dirty = true;
        }
        (Page::Pick, UP | DOWN, SINGLE) => {
            s.sel = (s.sel + if id == UP { n - 1 } else { 1 }) % n;
            say(s, b"", false);
        }
        (Page::Pick, MENU, SINGLE) => {
            if !on_ham_band((api.get_master_freq)()) {
                say(s, b"HAM BANDS ONLY", true);
            } else if let Err(why) = mode::ready(&s.station, s.sel) {
                say(s, why, true);
            } else if item.slot != 0 && s.clock.is_none() {
                say(s, b"SET THE CLOCK WITH 0", true);
            } else {
                s.page = Page::Confirm;
                say(s, b"", false);
            }
        }
        (Page::Confirm, MENU, SINGLE) => {
            s.left = if s.many && item.slot != 0 { 10 } else { 1 };
            if item.slot == 0 {
                send(api, s);
            } else {
                s.page = Page::Waiting;
                s.secs = u32::MAX;
                s.free = 0;
                (api.set_backlight_hold)(true);
                s.dirty = true;
            }
        }
        (Page::Confirm, EXIT, SINGLE) => {
            s.page = Page::Pick;
            say(s, b"", false);
        }
        (Page::Pick, EXIT, SINGLE) => {
            (api.handoff_write)(&mode::PLACE, 1);
            return AppResult::Chain(0);
        }
        _ => {}
    }
    AppResult::Continue
}

/// Until the slot begins. With several to send, it leaves some free after each, for
/// others to answer and for the transmitter to cool down.
fn wait(api: &Api, s: &mut State) {
    if tones::ptt_down() {
        s.page = Page::Pick;
        (api.set_backlight_hold)(false);
        return say(s, b"STOPPED", false);
    }
    let slot = mode::ITEMS[s.sel].slot * 10_000;
    let into = (api.uptime_100us)().wrapping_sub(s.clock.unwrap_or(0)) % slot;
    // A late tick still catches the start: both modes allow for a second.
    if into < 3_000 && s.secs != u32::MAX {
        if s.free > 0 {
            s.free -= 1;
            s.secs = u32::MAX;
            return;
        }
        if (api.squelch_open)() {
            say(s, b"IN USE: NEXT ONE", true);
            s.secs = u32::MAX;
            return;
        }
        return send(api, s);
    }
    let secs = (slot - into + s.free * slot) / 10_000 + 1;
    if secs != s.secs && into >= 3_000 {
        s.secs = secs;
        s.dirty = true;
    }
}

fn send(api: &Api, s: &mut State) {
    let p = pal();
    clear(api, mode::ITEMS[s.sel].name);
    text(api, 8, 24, b"SENDING", p.alert);
    preview(api, s, 40);
    (api.fill_rect)(8, H - 34, W as u16 - 16, 8, p.card_hi);
    text(api, 8, H - 14, b"PTT STOPS IT", p.dim);
    let result = mode::send(api, &s.station, s.sel);
    s.left -= 1;
    s.free = mode::ITEMS[s.sel].free;
    s.secs = u32::MAX;
    let going = result == Some(true) && s.left > 0;
    s.page = if going { Page::Waiting } else { Page::Pick };
    (api.set_backlight_hold)(going);
    match result {
        Some(true) => say(s, b"SENT", false),
        Some(false) => say(s, b"STOPPED", false),
        None => say(s, b"TX PROHIBITED", true),
    }
}

/// `done` of `all` on the bar of the sending page.
pub fn progress(api: &Api, done: usize, all: usize) {
    let wide = W as usize - 16;
    let (from, to) = (done * wide / all, (done + 1) * wide / all);
    (api.fill_rect)(8 + from as i16, H - 34, (to - from) as u16, 8, pal().alert);
}

fn text(api: &Api, x: i16, y: i16, s: &[u8], fg: u16) {
    (api.draw_text)(x, y, s.as_ptr(), s.len() as u16, fg, pal().bg, 1);
}

fn clear(api: &Api, title: &[u8]) {
    (api.fill_rect)(0, 0, W as u16, H as u16, pal().bg);
    app_theme::title(api, title, b"");
}

/// What goes on the air, over as many lines as it needs, and where.
fn preview(api: &Api, s: &State, y: i16) -> i16 {
    let p = pal();
    let mut buf = [0u8; 80];
    let n = mode::shown(&s.station, s.sel, &mut buf);
    let mut f = [0u8; 16];
    let len = (api.fmt_freq)((api.get_master_freq)(), f.as_mut_ptr()) as usize;
    text(api, 8, y, &f[..len.min(16)], p.accent);
    let mut at = y + 12;
    for part in buf[..n].chunks((W as usize - 16) / 6).take(4) {
        text(api, 8, at, part, p.text);
        at += 11;
    }
    at
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    s.dirty = false;
    let item = &mode::ITEMS[s.sel];
    clear(api, if s.page == Page::Pick { mode::TITLE } else { item.name });
    if s.page == Page::Pick {
        for (i, item) in mode::ITEMS.iter().enumerate() {
            let y = 16 + 12 * i as i16;
            let bg = app_theme::row(api, y, 12, i == s.sel);
            (api.draw_text)(8, y + 1, item.name.as_ptr(), item.name.len() as u16, p.text, bg, 1);
        }
        let y = 20 + 12 * mode::ITEMS.len() as i16;
        text(api, 8, y, item.about, p.dim);
        preview(api, s, y + 12);
    } else {
        text(api, 8, 18, if s.page == Page::Confirm { b"SEND THIS?" } else { b"WAITING TO SEND" }, p.warn);
        let y = preview(api, s, 32);
        if item.slot != 0 {
            text(api, 8, y, if s.many { b"10 TIMES, LOW POWER" } else { b"ONCE, LOW POWER" }, p.dim);
        } else {
            text(api, 8, y, b"LOW POWER", p.dim);
        }
        if s.page == Page::Waiting && s.secs != u32::MAX {
            let mut n = [0u8; 10];
            let len = (api.fmt_u32)(s.secs, n.as_mut_ptr()) as usize;
            text(api, W - 8 - 6 * len as i16, 18, &n[..len], p.accent);
        }
    }
    if !s.note.is_empty() {
        text(api, 8, H - 24, s.note, if s.bad { p.alert } else { p.ok });
    } else if item.slot != 0 && s.page != Page::Waiting {
        text(api, 8, H - 24, if TALL { b"0 AT EVEN MINUTE" } else { b"0 AT AN EVEN MINUTE" }, p.dim);
    }
    let hint: &[u8] = match (s.page, item.slot) {
        (Page::Waiting, _) => b"ANY KEY STOPS",
        (Page::Confirm, 0) => b"MENU SEND",
        (Page::Confirm, _) => b"MENU SEND  # TIMES",
        _ => b"MENU GO ON",
    };
    text(api, 8, H - 12, hint, if s.page == Page::Confirm { p.alert } else { p.accent });
}
