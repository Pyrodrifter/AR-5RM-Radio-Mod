//! FOX BEACON: for hiding a radio that others look for. It sends a five-second tone to take
//! a bearing on and then FOX DE and your call sign in Morse, over and over.
//!
//! It transmits only after a second press on its own page, at Low power, on the home
//! screen's frequency, and only on the US ham bands from 2 meters to 70 cm. It waits while
//! someone is talking and stops by itself after an hour. PTT stops it at any time, and so
//! does any key while it isn't sending.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../code.rs"]
mod code;
use code::marks;

#[cfg(target_os = "none")]
#[allow(dead_code)] // it only writes
#[path = "../../../rf_bus.rs"]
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

const R_STATE: u8 = 0x30;
const R_GAIN: u8 = 0x70;
const R_TONE: u8 = 0x71;
/// As the firmware sets them for its own transmitted tones.
const TONE_ON: u16 = 0x8000 | (60 << 8);
const STATE_TX_TONE: u16 = 0xC3FA;
/// 700 Hz, as the RF chip counts it.
const PITCH: u16 = (700 * 1_032_444 / 100_000) as u16;
const LOW_POWER: u8 = 1;

const PKG: &[u8] = b"MORSE";
const CALL: usize = 8;
const SHORTEST: usize = 3;
const EVERY: [(&[u8], u32); 4] = [(b"30 S", 30), (b"1 MIN", 60), (b"2 MIN", 120), (b"5 MIN", 300)];
const BEARING: u32 = 50_000;
/// 13 words a minute.
const DOT: u32 = 923;
const LAST: u32 = 36_000_000; // an hour
const TAP: u32 = 10_000;
const LETTERS: [&[u8]; 10] = [b"0/", b"1", b"ABC2", b"DEF3", b"GHI4", b"JKL5", b"MNO6", b"PQRS7", b"TUV8", b"WXYZ9"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Setup,
    Confirm,
    Running,
}

struct State {
    page: Page,
    call: [u8; CALL],
    len: usize,
    /// The key being tapped through its letters, and when it was last pressed.
    tap: Option<(u8, usize)>,
    tapped: u32,
    every: usize,
    began: u32,
    due: u32,
    sent: u32,
    waiting: bool,
    note: &'static [u8],
    secs: u32,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State {
    page: Page::Setup,
    call: [0; CALL],
    len: 0,
    tap: None,
    tapped: 0,
    every: 1,
    began: 0,
    due: 0,
    sent: 0,
    waiting: false,
    note: b"",
    secs: 0,
    full: true,
    dirty: true,
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    let now = (api.uptime_100us)();
    match ev {
        AppEvent::Enter => {
            s.page = Page::Setup;
            s.full = true;
            s.note = b"";
            load(api, s);
            listen(api);
        }
        AppEvent::Leave => stop(api, s, b""),
        AppEvent::Key { id, kind } => return key(api, s, now, id, kind),
        AppEvent::Tick { .. } => tick(api, s, now),
        AppEvent::Draw => draw(api, s),
    }
    AppResult::Continue
}

/// The call sign is kept where the game packs keep their scores, four letters to a number.
fn load(api: &Api, s: &mut State) {
    let mut kept = [0u32; scores::IDS];
    if scores::load(api, PKG, &mut kept) & 0b110 == 0b110 {
        s.call[..4].copy_from_slice(&kept[1].to_le_bytes());
        s.call[4..].copy_from_slice(&kept[2].to_le_bytes());
    }
    s.len = s.call.iter().position(|&c| marks(c) == 0).unwrap_or(CALL);
}

fn save(api: &Api, s: &State) {
    let mut kept = [0u32; scores::IDS];
    let have = scores::load(api, PKG, &mut kept);
    for (id, part) in s.call.chunks_exact(4).enumerate() {
        let v = u32::from_le_bytes([part[0], part[1], part[2], part[3]]);
        if have & 2 << id == 0 || kept[id + 1] != v {
            scores::save(api, PKG, id as u8 + 1, v);
        }
    }
}

fn listen(api: &Api) {
    let hz = (api.get_master_freq)();
    (api.set_modulation)(0);
    (api.set_bandwidth)((api.get_master_wide)());
    (api.set_subaudio_rx)(0);
    (api.set_sql_level)((api.settings_get)(0).clamp(1, 9) as u8);
    (api.set_rx_freq)(hz);
    (api.set_tx_freq)(hz);
    (api.enter_rx)();
}

fn on_ham_band(hz: u32) -> bool {
    matches!(hz, 144_000_000..=148_000_000 | 222_000_000..=225_000_000 | 420_000_000..=450_000_000)
}

/// Ends the beacon. The transmitter is already off: `send` always turns it off itself.
fn stop(api: &Api, s: &mut State, note: &'static [u8]) {
    if s.page == Page::Running {
        (api.set_backlight_hold)(false);
        s.page = Page::Setup;
        s.note = note;
        s.full = true;
    }
}

fn key(api: &Api, s: &mut State, now: u32, id: u8, kind: u8) -> AppResult {
    match (s.page, id, kind) {
        (Page::Running, _, PRESS) => stop(api, s, b"STOPPED"),
        (Page::Setup, KEY_EXIT, SINGLE) => return to_menu(api, 1),
        (Page::Setup, KEY_MENU, SINGLE) => {
            s.tap = None;
            s.dirty = true;
            if s.len < SHORTEST {
                s.note = b"TYPE YOUR CALL SIGN";
            } else if !on_ham_band((api.get_master_freq)()) {
                s.note = b"HAM BANDS ONLY";
            } else {
                save(api, s);
                s.page = Page::Confirm;
                s.full = true;
            }
        }
        (Page::Setup, KEY_POUND, PRESS) => {
            s.every = (s.every + 1) % EVERY.len();
            s.dirty = true;
        }
        (Page::Setup, KEY_STAR, PRESS) if s.len > 0 => {
            s.len -= 1;
            s.call[s.len] = 0;
            s.tap = None;
            s.dirty = true;
        }
        (Page::Setup, 0..=9, PRESS) => {
            let set = LETTERS[id as usize];
            match s.tap {
                Some((k, i)) if k == id => {
                    let i = (i + 1) % set.len();
                    s.call[s.len - 1] = set[i];
                    s.tap = Some((id, i));
                }
                _ if s.len < CALL => {
                    s.call[s.len] = set[0];
                    s.len += 1;
                    s.tap = Some((id, 0));
                }
                _ => {}
            }
            s.tapped = now;
            s.note = b"";
            s.dirty = true;
        }
        (Page::Confirm, KEY_MENU, SINGLE) => {
            s.page = Page::Running;
            s.began = now;
            s.due = now;
            s.sent = 0;
            s.waiting = false;
            s.full = true;
            (api.set_backlight_hold)(true);
        }
        (Page::Confirm, KEY_EXIT, SINGLE) => {
            s.page = Page::Setup;
            s.full = true;
        }
        _ => {}
    }
    AppResult::Continue
}

fn tick(api: &Api, s: &mut State, now: u32) {
    if s.tap.is_some() && now.wrapping_sub(s.tapped) > TAP {
        s.tap = None;
        s.dirty = true;
    }
    if s.page != Page::Running || s.full {
        return;
    }
    if ptt_down() {
        stop(api, s, b"STOPPED");
        return;
    }
    if now.wrapping_sub(s.began) >= LAST {
        stop(api, s, b"AN HOUR IS UP");
        return;
    }
    let left = s.due.wrapping_sub(now) as i32;
    if left > 0 {
        let secs = left as u32 / 10_000 + 1;
        s.dirty |= secs != s.secs;
        s.secs = secs;
        return;
    }
    let busy = (api.squelch_open)();
    if busy != s.waiting {
        s.waiting = busy;
        s.dirty = true;
    }
    if busy {
        return;
    }
    s.due = now.wrapping_add(EVERY[s.every].1 * 10_000);
    s.secs = 0;
    s.sent += 1;
    show_state(api, s, true);
    match send(api, &s.call[..s.len]) {
        // The next tick shows how long it is until the next one.
        Ok(()) => listen(api),
        Err(why) => {
            listen(api);
            stop(api, s, why);
        }
    }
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

struct Sender<'a> {
    api: &'a Api,
    at: u32,
}

impl Sender<'_> {
    /// Tone or silence for this long. False if PTT was pressed.
    fn hold(&mut self, tone: bool, time: u32) -> bool {
        bus::write(R_GAIN, if tone { TONE_ON } else { 0 });
        self.at = self.at.wrapping_add(time);
        while (self.at.wrapping_sub((self.api.uptime_100us)()) as i32) > 0 {
            if ptt_down() || switched_off() {
                return false;
            }
        }
        true
    }

    fn word(&mut self, word: &[u8]) -> bool {
        for &c in word {
            let m = marks(c);
            for i in (0..7 - m.leading_zeros()).rev() {
                let long = if m >> i & 1 != 0 { 3 * DOT } else { DOT };
                if !(self.hold(true, long) && self.hold(false, DOT)) {
                    return false;
                }
            }
            // With the gap after the last mark, three dots between letters.
            if !self.hold(false, 2 * DOT) {
                return false;
            }
        }
        // And seven between words.
        self.hold(false, 4 * DOT)
    }
}

fn send(api: &Api, call: &[u8]) -> Result<(), &'static [u8]> {
    (api.set_power)(LOW_POWER);
    (api.set_subaudio_tx)(0);
    (api.set_tx_enabled)(true);
    (api.set_ptt)(true);
    let keyed = (api.tx_state)() & 1 != 0;
    let mut result = Err(&b"TX PROHIBITED"[..]);
    if keyed {
        bus::write(R_TONE, PITCH);
        bus::write(R_GAIN, 0);
        bus::write(R_STATE, 0);
        bus::write(R_STATE, STATE_TX_TONE);
        let mut sender = Sender { api, at: (api.uptime_100us)() };
        let done = sender.hold(false, 3_000)
            && sender.hold(true, BEARING)
            && sender.hold(false, 7 * DOT)
            && sender.word(b"FOX")
            && sender.word(b"DE")
            && sender.word(call);
        result = if done { Ok(()) } else { Err(b"STOPPED") };
        bus::write(R_GAIN, 0);
        bus::write(R_TONE, 0);
    }
    (api.set_ptt)(false);
    (api.set_tx_enabled)(false);
    result
}

fn frequency(api: &Api, y: i16) {
    let p = pal();
    let mut f = [0u8; 16];
    let len = (api.fmt_freq)((api.get_master_freq)(), f.as_mut_ptr()) as usize;
    text(api, 6, y, &f[..len], p.text, p.bg, F9);
}

/// The line on the running page that says what it's doing.
fn show_state(api: &Api, s: &State, sending: bool) {
    let p = pal();
    (api.fill_rect)(0, BAR + 46, W as u16, 26, p.bg);
    let next = Line::new().s(b"NEXT IN ").n(api, s.secs).s(b" S");
    let (what, color): (&[u8], u16) = if sending {
        (b"SENDING", p.alert)
    } else if s.waiting {
        (b"CHANNEL IN USE", p.warn)
    } else {
        (next.as_bytes(), p.ok)
    };
    text(api, 6, BAR + 46, what, color, p.bg, F6);
    let sent = Line::new().s(b"TIMES SENT ").n(api, s.sent);
    text(api, 6, BAR + 60, sent.as_bytes(), p.dim, p.bg, F6);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, BAR, W as u16, (H - BAR) as u16, p.bg);
        bar(api, b"FOX BEACON");
        s.dirty = true;
        match s.page {
            Page::Setup => {
                text(api, 6, BAR + 4, b"YOUR CALL SIGN", p.dim, p.bg, F6);
                text(api, 6, H - 36, b"0-9 TYPE  * BACK", p.dim, p.bg, F6);
                text(api, 6, H - 24, b"# HOW OFTEN", p.dim, p.bg, F6);
                text(api, 6, H - 12, b"MENU GO ON", p.accent, p.bg, F6);
            }
            Page::Confirm => {
                text(api, 6, BAR + 4, b"SEND A TONE AND", p.dim, p.bg, F6);
                let line = Line::new().s(b"FOX DE ").s(&s.call[..s.len]);
                text(api, 6, BAR + 16, line.as_bytes(), p.text, p.bg, F6);
                frequency(api, BAR + 30);
                let every = Line::new().s(b"EVERY ").s(EVERY[s.every].0);
                text(api, 6, BAR + 52, every.as_bytes(), p.text, p.bg, F6);
                text(api, 6, BAR + 64, b"LOW POWER", p.text, p.bg, F6);
                text(api, 6, H - 24, b"MENU START", p.alert, p.bg, F6);
                text(api, 6, H - 12, b"EXIT BACK", p.dim, p.bg, F6);
            }
            Page::Running => {
                let line = Line::new().s(b"FOX DE ").s(&s.call[..s.len]);
                text(api, 6, BAR + 6, line.as_bytes(), p.accent, p.bg, F6);
                frequency(api, BAR + 22);
                text(api, 6, H - 24, b"PTT STOPS IT, OR", p.dim, p.bg, F6);
                text(api, 6, H - 12, b"A KEY IN BETWEEN", p.dim, p.bg, F6);
            }
        }
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    match s.page {
        Page::Setup => {
            (api.fill_rect)(6, BAR + 16, (CALL as i16 * 9 + 6) as u16, 20, p.card);
            text(api, 9, BAR + 17, &s.call[..s.len], p.text, p.card, F9);
            if s.len < CALL || s.tap.is_some() {
                let under = s.len - usize::from(s.tap.is_some());
                (api.fill_rect)(9 + under as i16 * 9, BAR + 33, 8, 2, p.accent);
            }
            (api.fill_rect)(0, BAR + 42, W as u16, 24, p.bg);
            let every = Line::new().s(b"EVERY ").s(EVERY[s.every].0);
            text(api, 6, BAR + 42, every.as_bytes(), p.text, p.bg, F6);
            text(api, 6, BAR + 56, s.note, p.warn, p.bg, F6);
        }
        Page::Running => show_state(api, s, false),
        Page::Confirm => {}
    }
}
