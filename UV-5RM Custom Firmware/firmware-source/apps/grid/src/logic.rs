//! GRID: the ham grid square of where you are, and the distance and direction to another
//! one. It starts at the position in SETTINGS, and both squares can be typed over.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult, SETTING_COORD_NOT_SET};
use game_kit::*;

#[path = "../../folder/trig.rs"]
mod trig;
use trig::{atan2, cos, sin, sqrt, whole};

const CELLS: usize = 6;
const BOX_X: i16 = 50;
const FROM_Y: i16 = 18;
const TO_Y: i16 = 42;
/// The middle of the compass.
const CX: i16 = 132;
const CY: i16 = 90;

type Square = [u8; CELLS];

struct State {
    squares: [Square; 2],
    /// The position from SETTINGS, in degrees, until its square is typed over.
    exact: Option<(f32, f32)>,
    /// The letter being changed: 0..6 in the first square, 6..12 in the second.
    at: usize,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State { squares: [*b"FN31PR"; 2], exact: None, at: CELLS, full: true, dirty: true };

/// The square of a position in units of 1e-5 degrees.
pub fn square(lat: i32, lon: i32) -> Square {
    let (y, x) = ((lat + 9_000_000).clamp(0, 17_999_999) as u32, (lon + 18_000_000).clamp(0, 35_999_999) as u32);
    [
        b'A' + (x / 2_000_000) as u8,
        b'A' + (y / 1_000_000) as u8,
        b'0' + (x % 2_000_000 / 200_000) as u8,
        b'0' + (y % 1_000_000 / 100_000) as u8,
        b'A' + (x % 200_000 * 12 / 100_000) as u8,
        b'A' + (y % 100_000 * 24 / 100_000) as u8,
    ]
}

/// The latitude and longitude of the middle of a square, in degrees.
pub fn middle(s: &Square) -> (f32, f32) {
    let v = |i: usize, zero: u8| (s[i] - zero) as f32;
    (
        v(1, b'A') * 10.0 + v(3, b'0') + (v(5, b'A') + 0.5) / 24.0 - 90.0,
        v(0, b'A') * 20.0 + v(2, b'0') * 2.0 + (v(4, b'A') + 0.5) / 12.0 - 180.0,
    )
}

/// Kilometers and degrees from north, along the shortest way.
pub fn path(from: (f32, f32), to: (f32, f32)) -> (f32, f32) {
    let across = to.1 - from.1;
    let (up, over) = (sin((to.0 - from.0) / 2.0), sin(across / 2.0));
    let a = up * up + cos(from.0) * cos(to.0) * over * over;
    let km = 2.0 * atan2(sqrt(a), sqrt(1.0 - a)) * 111.194_93;
    let y = sin(across) * cos(to.0);
    let x = cos(from.0) * sin(to.0) - sin(from.0) * cos(to.0) * cos(across);
    (km, atan2(y, x))
}

/// The first and last characters a place in the square can have.
fn range(place: usize) -> (u8, u8) {
    [(b'A', b'R'), (b'0', b'9'), (b'A', b'X')][place / 2]
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            let (lat, lon) = ((api.settings_get)(5) as i32, (api.settings_get)(6) as i32);
            s.exact = None;
            if lat != SETTING_COORD_NOT_SET && lon != SETTING_COORD_NOT_SET {
                s.squares = [square(lat, lon); 2];
                s.exact = Some((lat as f32 / 100_000.0, lon as f32 / 100_000.0));
            }
            s.at = CELLS;
            s.full = true;
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS } => key(s, id),
        AppEvent::Key { id: id @ (KEY_UP | KEY_DOWN), kind: REPEAT } => key(s, id),
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn key(s: &mut State, id: u8) {
    let place = s.at % CELLS;
    let (low, high) = range(place);
    let cell = &mut s.squares[s.at / CELLS][place];
    let old = *cell;
    let mut step = 0;
    match id {
        KEY_UP => *cell = if old == high { low } else { old + 1 },
        KEY_DOWN => *cell = if old == low { high } else { old - 1 },
        KEY_MENU | KEY_POUND => step = 1,
        KEY_STAR => step = 2 * CELLS - 1,
        0..=9 if low == b'0' => {
            *cell = b'0' + id;
            step = 1;
        }
        // Letters as on a phone: the same key again gives the next one.
        2..=9 => {
            let first = b"ADGJMPTW"[id as usize - 2];
            let last = b"CFILOSVZ"[id as usize - 2].min(high);
            if first <= last {
                *cell = if (first..last).contains(&old) { old + 1 } else { first };
            }
        }
        _ => return,
    }
    if *cell != old && s.at < CELLS {
        s.exact = None;
    }
    s.at = (s.at + step) % (2 * CELLS);
    s.dirty = true;
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"GRID", b"");
        text(api, 8, FROM_Y + 5, b"FROM", p.dim, p.bg, F6);
        text(api, 8, TO_Y + 5, b"TO", p.dim, p.bg, F6);
        text(api, 8, H - 11, b"MENU NEXT  * BACK", p.dim, p.bg, F6);
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    for i in 0..2 * CELLS {
        let on = i == s.at;
        let (x, y) = (BOX_X + (i % CELLS) as i16 * 13, if i < CELLS { FROM_Y } else { TO_Y });
        let bg = if on { p.accent } else { p.card };
        (api.fill_rect)(x, y, 12, 20, bg);
        text(api, x + 2, y + 1, &s.squares[i / CELLS][i % CELLS..][..1], if on { p.bg } else { p.text }, bg, F9);
    }
    (api.fill_rect)(131, FROM_Y + 5, 29, 10, p.bg);
    if s.exact.is_some() {
        text(api, 134, FROM_Y + 5, b"YOU", p.ok, p.bg, F6);
    }
    (api.fill_rect)(0, 66, W as u16, 48, p.bg);
    let same = s.squares[0] == s.squares[1];
    if same {
        text(api, 8, 72, b"SAME SQUARE", p.dim, p.bg, F6);
        return;
    }
    let (km, way) = path(s.exact.unwrap_or(middle(&s.squares[0])), middle(&s.squares[1]));
    let miles = Line::new().n(api, whole(km * 0.621_371 + 0.5) as u32).s(b" MI");
    text(api, 8, 67, miles.as_bytes(), p.text, p.bg, F9);
    let line = Line::new().n(api, whole(km + 0.5) as u32).s(b" KM");
    text(api, 8, 86, line.as_bytes(), p.dim, p.bg, F6);
    let degrees = whole(way + 0.5) as u32 % 360;
    let point = (degrees * 2 + 45) / 90 % 8;
    const POINTS: [&[u8]; 8] = [b" N", b" NE", b" E", b" SE", b" S", b" SW", b" W", b" NW"];
    let line = Line::new().n(api, degrees).s(b" DEG").s(POINTS[point as usize]);
    text(api, 8, 100, line.as_bytes(), p.accent, p.bg, F6);
    (api.draw_circle)(CX, CY, 20, p.line, false);
    text(api, CX - 2, CY - 19, b"N", p.dim, p.bg, F5);
    let at = |far: f32, turn: f32| (CX + whole(sin(way + turn) * far) as i16, CY - whole(cos(way + turn) * far) as i16);
    let tip = at(17.0, 0.0);
    for (far, turn) in [(12.0, 180.0), (11.0, 25.0), (11.0, -25.0)] {
        let end = at(far, turn);
        (api.draw_line)(tip.0, tip.1, end.0, end.1, p.accent);
    }
}
