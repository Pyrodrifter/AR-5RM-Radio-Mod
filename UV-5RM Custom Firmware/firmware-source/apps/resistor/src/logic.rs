//! RESISTOR: the value of a resistor from its colored bands, for four and five bands.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const fn rgb(r: u16, g: u16, b: u16) -> u16 {
    ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
}

const GOLD: u8 = 10;
const SILVER: u8 = 11;

/// Name, color, and tolerance in hundredths of a percent, 0 for none.
static COLORS: [(&[u8], u16, u16); 12] = [
    (b"BLACK", rgb(16, 16, 16), 0),
    (b"BROWN", rgb(120, 64, 16), 100),
    (b"RED", rgb(216, 24, 24), 200),
    (b"ORANGE", rgb(255, 128, 0), 0),
    (b"YELLOW", rgb(255, 224, 0), 0),
    (b"GREEN", rgb(0, 144, 48), 50),
    (b"BLUE", rgb(24, 72, 216), 25),
    (b"VIOLET", rgb(152, 40, 200), 10),
    (b"GRAY", rgb(128, 128, 128), 5),
    (b"WHITE", rgb(255, 255, 255), 0),
    (b"GOLD", rgb(200, 152, 40), 500),
    (b"SILVER", rgb(184, 192, 200), 1000),
];
const BODY: u16 = rgb(136, 192, 208);
const BODY_Y: i16 = 22;
const BODY_H: i16 = 34;

struct State {
    /// Three digits (the first isn't used with four bands), the zeros and the tolerance.
    bands: [u8; 5],
    five: bool,
    at: usize,
    dirty: bool,
}

const START: State = State { bands: [1, 4, 7, 2, GOLD], five: false, at: 1, dirty: true };

static mut STATE: State = START;

/// Whether a color can be in a band.
fn allowed(s: &State, band: usize, color: u8) -> bool {
    match band {
        4 => COLORS[color as usize].2 != 0,
        3 => true,
        _ => color < 10 && (color > 0 || band > usize::from(!s.five)),
    }
}

/// In hundredths of an ohm.
pub fn value(bands: &[u8; 5], five: bool) -> u64 {
    let mut v = (if five { bands[0] as u64 * 100 } else { 0 }) + bands[1] as u64 * 10 + bands[2] as u64;
    match bands[3] {
        SILVER => {}
        GOLD => v *= 10,
        zeros => {
            for _ in 0..zeros + 2 {
                v *= 10;
            }
        }
    }
    v
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => *s = START,
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: kind @ (PRESS | REPEAT) } if kind == PRESS || matches!(id, KEY_UP | KEY_DOWN) => key(s, id),
        AppEvent::Draw if s.dirty => {
            s.dirty = false;
            draw(api, s);
        }
        _ => {}
    }
    AppResult::Continue
}

fn key(s: &mut State, id: u8) {
    let first = usize::from(!s.five);
    match id {
        KEY_UP | KEY_DOWN => {
            let step = if id == KEY_UP { 1 } else { 11 };
            let mut c = s.bands[s.at];
            loop {
                c = (c + step) % 12;
                if allowed(s, s.at, c) {
                    break;
                }
            }
            s.bands[s.at] = c;
        }
        KEY_MENU | KEY_POUND => s.at = if s.at == 4 { first } else { s.at + 1 },
        KEY_STAR => {
            s.five = !s.five;
            s.at = usize::from(!s.five);
        }
        // A digit is its own color, in every band where that makes sense.
        0..=9 if allowed(s, s.at, id) => {
            s.bands[s.at] = id;
            s.at = if s.at == 4 { first } else { s.at + 1 };
        }
        _ => return,
    }
    s.dirty = true;
}

/// Up to two decimals, without zeros at the end.
fn decimal(api: &Api, line: Line, hundredths: u32) -> Line {
    let line = line.n(api, hundredths / 100);
    match hundredths % 100 {
        0 => line,
        d if d % 10 == 0 => line.s(b".").n(api, d / 10),
        d => line.s(if d < 10 { b".0" } else { b"." }).n(api, d),
    }
}

fn draw(api: &Api, s: &State) {
    let p = pal();
    (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
    title(api, b"RESISTOR", if s.five { b"5 BANDS" } else { b"4 BANDS" });
    (api.fill_rect)(0, BODY_Y + BODY_H / 2 - 1, W as u16, 3, p.dim);
    (api.fill_rect)(22, BODY_Y + 2, 116, BODY_H as u16 - 4, BODY);
    (api.fill_rect)(20, BODY_Y, 24, BODY_H as u16, BODY);
    (api.fill_rect)(116, BODY_Y, 24, BODY_H as u16, BODY);
    let first = usize::from(!s.five);
    for band in first..5 {
        let place = band - first;
        let x = if band == 4 { 122 } else { 28 + place as i16 * if s.five { 21 } else { 26 } };
        let (y, h) = if band == 4 || place == 0 { (BODY_Y, BODY_H) } else { (BODY_Y + 2, BODY_H - 4) };
        (api.fill_rect)(x, y, 10, h as u16, COLORS[s.bands[band] as usize].1);
        if band == s.at {
            (api.fill_rect)(x, BODY_Y + BODY_H + 3, 10, 3, p.accent);
        }
    }
    let (color, _, _) = COLORS[s.bands[s.at] as usize];
    let what: &[u8] = [&b"DIGIT"[..], b"DIGIT", b"DIGIT", b"ZEROS", b"TOLERANCE"][s.at];
    text(api, 8, 65, what, p.dim, p.bg, F6);
    text_right(api, W - 8, 65, color, p.accent, p.bg, F6);
    let v = value(&s.bands, s.five);
    let (unit, name): (u64, &[u8]) = match v / 100 {
        0..=999 => (1, b" OHM"),
        1_000..=999_999 => (1_000, b"K OHM"),
        1_000_000..=999_999_999 => (1_000_000, b"M OHM"),
        _ => (1_000_000_000, b"G OHM"),
    };
    let line = decimal(api, Line::new(), (v / unit) as u32).s(name);
    text(api, 8, 80, line.as_bytes(), p.text, p.bg, F9);
    let line = decimal(api, Line::new().s(b"WITHIN "), COLORS[s.bands[4] as usize].2 as u32).s(b"%");
    text(api, 8, 100, line.as_bytes(), p.dim, p.bg, F6);
    text(api, 2, H - 11, b"ARROWS COLOR MENU NEXT * 5", p.dim, p.bg, F6);
}
