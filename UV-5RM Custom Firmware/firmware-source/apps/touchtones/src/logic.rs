//! TOUCH TONES: shows the keypad tones (DTMF) that are sent on the home screen's channel,
//! with the radio chip's own decoder. Receive only.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/listen.rs"]
mod listen;
use listen::bus;

const R_READY: u8 = 0x0C;
const R_CLEAR: u8 = 0x02;
const R_DIGIT: u8 = 0x0B;
const R_ENABLE: u8 = 0x24;
const R_MODE: u8 = 0x3F;
/// As in the firmware's `enter_dtmf_mode`.
const ENABLE: u16 = 0x807F | 130 << 7;
const MODE: u16 = 0x0800;

/// In the chip's order, and as they are on a keypad.
static DIGITS: &[u8; 16] = b"0123456789ABCD*#";
static PAD: &[u8; 16] = b"123A456B789C*0#D";
const COLS: usize = 8;
const MOST: usize = COLS * 4;
/// A gap this long starts a new number.
const GAP: u32 = 30_000;
const LIT: u32 = 4_000;

struct State {
    heard: [u8; MOST],
    len: usize,
    quiet: u32,
    lit: u8,
    open: bool,
    before: (u16, u16),
    full: bool,
    pad: bool,
    list: bool,
}

const EMPTY: State = State {
    heard: [0; MOST], len: 0, quiet: 0, lit: 0, open: false, before: (0, 0), full: true, pad: true, list: true,
};
static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            *s = EMPTY;
            listen::listen(api);
            s.before = (bus::read(R_ENABLE), bus::read(R_MODE));
            bus::write(R_ENABLE, ENABLE);
            bus::write(R_MODE, MODE);
        }
        AppEvent::Leave => {
            bus::write(R_MODE, s.before.1);
            bus::write(R_ENABLE, s.before.0);
            listen::stop(api);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: KEY_MENU, kind: SINGLE } => (s.len, s.lit, s.list, s.pad) = (0, 0, true, true),
        AppEvent::Tick { dt_100us } => tick(api, s, dt_100us),
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn add(s: &mut State, c: u8) {
    if s.len == MOST {
        // The first line goes off the top.
        for i in COLS..MOST {
            s.heard[i - COLS] = s.heard[i];
        }
        s.len -= COLS;
    }
    s.heard[s.len] = c;
    s.len += 1;
    s.list = true;
}

fn tick(api: &Api, s: &mut State, dt: u32) {
    s.quiet = s.quiet.saturating_add(dt);
    if s.lit != 0 && s.quiet >= LIT {
        s.lit = 0;
        s.pad = true;
    }
    let open = (api.squelch_open)();
    if open != s.open {
        s.open = open;
        listen::status(api, 18, open);
    }
    if bus::read(R_READY) & 1 != 0 {
        bus::write(R_CLEAR, 0);
        // Without a signal it's only noise.
        if open {
            let digit = DIGITS[(bus::read(R_DIGIT) >> 8 & 15) as usize];
            if s.quiet >= GAP && s.len > 0 {
                add(s, b' ');
            }
            add(s, digit);
            (s.lit, s.quiet, s.pad) = (digit, 0, true);
        }
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"TOUCH TONES", b"");
        listen::status(api, 18, s.open);
        text(api, 8, H - 11, b"MENU CLEAR", p.dim, p.bg, F6);
        (s.pad, s.list) = (true, true);
    }
    if core::mem::replace(&mut s.pad, false) {
        for (i, c) in PAD.iter().enumerate() {
            let (x, y) = (8 + i as i16 % 4 * 18, 36 + i as i16 / 4 * 18);
            let (bg, fg) = if *c == s.lit { (p.accent, p.bg) } else { (p.card, p.text) };
            (api.fill_rect)(x, y, 16, 16, bg);
            text(api, x + 5, y + 3, &[*c], fg, bg, F6);
        }
    }
    if core::mem::replace(&mut s.list, false) {
        (api.fill_rect)(84, 35, 74, 76, p.bg);
        if s.len == 0 {
            text(api, 86, 46, b"PRESS KEYS", p.dim, p.bg, F6);
            text(api, 86, 58, b"ON ANOTHER", p.dim, p.bg, F6);
            text(api, 86, 70, b"RADIO WHILE", p.dim, p.bg, F6);
            text(api, 86, 82, b"IT SENDS", p.dim, p.bg, F6);
        }
        for (i, line) in s.heard[..s.len].chunks(COLS).enumerate() {
            text(api, 86, 35 + i as i16 * 19, line, p.text, p.bg, F9);
        }
    }
}
