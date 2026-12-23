//! UNITS: type a number and read it in the other unit. MENU turns it round.

use app_theme::{row, title};
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

/// From, to, and what one is in the other, in 2^24ths, both ways.
static KINDS: [(&[u8], &[u8], u64, u64); 8] = [
    kind(b"MILES", b"KM", 1.609_344),
    kind(b"FEET", b"METERS", 0.3048),
    kind(b"INCHES", b"CM", 2.54),
    kind(b"DEG F", b"DEG C", 5.0 / 9.0),
    kind(b"POUNDS", b"KG", 0.453_592_37),
    kind(b"GALLONS", b"LITERS", 3.785_411_784),
    kind(b"PSI", b"KPA", 6.894_757_293),
    kind(b"ACRES", b"HECTARES", 0.404_685_642_24),
];
const HEAT: usize = 3;
const DIGITS: usize = 8;

const fn kind(from: &'static [u8], to: &'static [u8], by: f64) -> (&'static [u8], &'static [u8], u64, u64) {
    const ONE: f64 = (1 << 24) as f64;
    (from, to, (by * ONE + 0.5) as u64, (ONE / by + 0.5) as u64)
}

struct State {
    which: usize,
    back: bool,
    typed: [u8; DIGITS],
    n: usize,
    minus: bool,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State { which: 0, back: false, typed: [0; DIGITS], n: 0, minus: false, full: true, dirty: true };

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    let n = KINDS.len();
    match ev {
        AppEvent::Enter => {
            *s = State { which: 0, back: false, typed: [b'1'; DIGITS], n: 1, minus: false, full: true, dirty: true };
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: id @ (KEY_UP | KEY_DOWN), kind: PRESS | REPEAT } => {
            s.which = (s.which + if id == KEY_UP { n - 1 } else { 1 }) % n;
            s.minus &= s.which == HEAT;
            s.full = true;
        }
        AppEvent::Key { id, kind: PRESS } => {
            let point = s.typed[..s.n].iter().position(|&c| c == b'.');
            match id {
                KEY_MENU => {
                    s.back = !s.back;
                    s.full = true;
                }
                KEY_POUND => s.n = s.n.saturating_sub(1),
                KEY_STAR if s.which == HEAT => s.minus = !s.minus,
                KEY_STAR if point.is_none() && s.n < DIGITS - 1 => add(s, b'.'),
                // Up to 99999, and two places after the point.
                0..=9 if s.n < DIGITS && point.map_or(s.n < 5, |at| s.n - at < 3) => {
                    if s.n == 1 && s.typed[0] == b'0' {
                        s.n = 0;
                    }
                    add(s, b'0' + id);
                }
                _ => {}
            }
            s.dirty = true;
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn add(s: &mut State, c: u8) {
    s.typed[s.n] = c;
    s.n += 1;
}

/// What's typed, in hundredths.
fn hundredths(s: &State) -> i32 {
    let (mut v, mut places) = (0, None);
    for &c in &s.typed[..s.n] {
        if c == b'.' {
            places = Some(0);
        } else {
            v = v * 10 + (c - b'0') as i32;
            places = places.map(|p| p + 1);
        }
    }
    let v = v * [100, 10, 1][places.unwrap_or(0)];
    if s.minus { -v } else { v }
}

fn convert(s: &State) -> i32 {
    let v = hundredths(s);
    let (_, _, there, back) = KINDS[s.which];
    let by = |v: i32, f: u64| {
        let size = ((v.unsigned_abs() as u64 * f + (1 << 23)) >> 24) as i32;
        if v < 0 { -size } else { size }
    };
    match (s.which, s.back) {
        (HEAT, false) => by(v - 3200, there),
        (HEAT, true) => by(v, back) + 3200,
        (_, false) => by(v, there),
        (_, true) => by(v, back),
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let (a, b, ..) = KINDS[s.which];
    let (from, to) = if s.back { (b, a) } else { (a, b) };
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"UNITS", Line::new().n(api, s.which as u32 + 1).s(b"/").n(api, KINDS.len() as u32).as_bytes());
        text(api, 4, H - 22, if s.which == HEAT { b"0-9 TYPE  * MINUS  # BACK" } else { b"0-9 TYPE  * POINT  # BACK" }, p.dim, p.bg, F6);
        text(api, 4, H - 11, b"MENU SWAP  ARROWS UNIT", p.dim, p.bg, F6);
        s.dirty = true;
    }
    if core::mem::replace(&mut s.dirty, false) {
        let bg = row(api, 18, 38, true);
        text(api, 10, 21, from, p.dim, bg, F6);
        let typed = Line::new().s(if s.minus { b"-" } else { b"" }).s(&s.typed[..s.n]);
        let x = text(api, 10, 34, typed.as_bytes(), p.text, bg, F9);
        (api.fill_rect)(x + 1, 36, 2, 14, p.accent);
        (api.fill_rect)(2, 60, 156, 38, p.bg);
        text(api, 10, 63, to, p.dim, p.bg, F6);
        let v = convert(s);
        let size = v.unsigned_abs();
        let rest = [b'.', b'0' + (size / 10 % 10) as u8, b'0' + (size % 10) as u8];
        let line = Line::new().s(if v < 0 { b"-" } else { b"" }).n(api, size / 100).s(if size % 100 == 0 { b"" } else { &rest });
        text(api, 10, 76, line.as_bytes(), p.accent, p.bg, F9);
    }
}
