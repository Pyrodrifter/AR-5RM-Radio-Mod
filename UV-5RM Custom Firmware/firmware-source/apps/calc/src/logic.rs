//! CALCULATOR: plus, minus, times and divided by, with four places after the point and a
//! tape of the last lines. Counted in whole numbers, so 0.1 + 0.2 is 0.3.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

/// Everything is in ten-thousandths.
const ONE: i64 = 10_000;
const LIMIT: i64 = 999_999_999 * ONE;
/// Digits in front of the point that can be typed.
const DIGITS: u32 = 8;
const TAPE: usize = 4;
static SIGNS: [&[u8]; 5] = [b" ", b"+", b"-", b"X", b"/"];

/// `None` when it can't be done or doesn't fit.
pub fn work(a: i64, op: u8, b: i64) -> Option<i64> {
    // To the nearest, away from zero in the middle.
    let near = |v: i64, by: i64| (v.abs() + by / 2) / by * v.signum();
    let r = match op {
        1 => a + b,
        2 => a - b,
        3 => a.checked_mul(b / ONE)? + near(a * (b % ONE), ONE),
        4 if b != 0 => near(a * ONE, b.abs()) * b.signum(),
        4 => return None,
        _ => b,
    };
    (r.abs() <= LIMIT).then_some(r)
}

struct State {
    /// What's typed, with the number of places after the point plus 1, or 0 without a point.
    entry: i64,
    places: u32,
    typed: bool,
    acc: i64,
    op: u8,
    tape: [(u8, i64); TAPE],
    lines: usize,
    error: bool,
    full: bool,
    dirty: bool,
}

const EMPTY: State = State {
    entry: 0, places: 0, typed: false, acc: 0, op: 0, tape: [(0, 0); TAPE], lines: 0, error: false, full: true, dirty: true,
};
static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => *s = EMPTY,
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: SINGLE } => {
            key(s, id);
            s.dirty = true;
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn key(s: &mut State, id: u8) {
    if s.error {
        *s = EMPTY;
    }
    match id {
        0..=9 => {
            if !s.typed {
                (s.entry, s.places, s.typed) = (0, 0, true);
            }
            let d = id as i64;
            if s.places > 0 {
                if s.places <= 4 {
                    let unit = [1_000, 100, 10, 1][s.places as usize - 1];
                    s.entry += d * unit;
                    s.places += 1;
                }
            } else if s.entry < 10i64.pow(DIGITS - 1) * ONE {
                s.entry = s.entry * 10 + d * ONE;
            }
        }
        KEY_STAR => {
            if !s.typed {
                (s.entry, s.places, s.typed) = (0, 0, true);
            }
            s.places = s.places.max(1);
        }
        KEY_POUND if s.typed => {
            // The last digit, or the point.
            if s.places > 1 {
                let unit = [ONE, 1_000, 100, 10][s.places as usize - 2];
                s.entry -= s.entry % unit;
                s.places -= 1;
            } else if s.places == 1 {
                s.places = 0;
            } else if s.entry > 0 {
                s.entry = s.entry / (ONE * 10) * ONE;
            } else {
                s.typed = false;
            }
        }
        KEY_POUND => *s = EMPTY,
        KEY_UP | KEY_DOWN => {
            if s.typed {
                finish(s);
                s.op = 0;
            }
            s.op = if id == KEY_UP { s.op % 4 + 1 } else if s.op < 2 { 4 } else { s.op - 1 };
        }
        KEY_MENU if s.typed => {
            finish(s);
            s.op = 0;
        }
        _ => {}
    }
}

/// Puts what's typed on the tape and works it out.
fn finish(s: &mut State) {
    if s.lines == TAPE {
        for i in 1..TAPE {
            s.tape[i - 1] = s.tape[i];
        }
        s.lines -= 1;
    }
    s.tape[s.lines] = (s.op, s.entry);
    s.lines += 1;
    match work(s.acc, s.op, s.entry) {
        Some(v) => s.acc = v,
        None => s.error = true,
    }
    s.typed = false;
}

/// `places` as in `State`, or the shortest that's right with `None`.
#[inline(never)]
pub fn number(api: &Api, v: i64, places: Option<u32>) -> Line {
    let size = v.unsigned_abs();
    let mut line = Line::new().s(if v < 0 { b"-" } else { b"" }).n(api, (size / ONE as u64) as u32);
    let mut part = (size % ONE as u64) as u32;
    let mut show = match places {
        Some(p) => p,
        None if part == 0 => 0,
        None => 5,
    };
    if show > 0 {
        line = line.s(b".");
    }
    while show > 1 && (places.is_some() || part > 0) {
        line = line.n(api, part / 1000);
        part = part % 1000 * 10;
        show -= 1;
    }
    line
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"CALCULATOR", b"");
        text(api, 8, H - 22, b"ARROWS + - X /  MENU =", p.dim, p.bg, F6);
        text(api, 8, H - 11, b"* POINT   # RUB OUT", p.dim, p.bg, F6);
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    (api.fill_rect)(8, 17, 148, 48, p.bg);
    for (i, &(op, v)) in s.tape[..s.lines].iter().enumerate() {
        let y = 17 + (TAPE - s.lines + i) as i16 * 12;
        text(api, 20, y, SIGNS[op as usize], p.accent, p.bg, F6);
        text_right(api, 152, y, number(api, v, None).as_bytes(), p.dim, p.bg, F6);
    }
    let bg = app_theme::row(api, 68, 26, true);
    text(api, 10, 72, SIGNS[s.op as usize], p.accent, bg, F9);
    if s.error {
        text_right(api, 150, 72, b"CAN'T DO THAT", p.alert, bg, F9);
    } else {
        let line = if s.typed { number(api, s.entry, Some(s.places)) } else { number(api, s.acc, None) };
        text_right(api, 150, 72, line.as_bytes(), if s.typed { p.text } else { p.ok }, bg, F9);
    }
}
