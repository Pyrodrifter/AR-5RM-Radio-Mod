//! CALL SIGNS: type a call sign or its start, and see which country it's from, and for the
//! USA which states. The list is the ITU's (`prefixes.txt`): two letters or numbers that
//! start a call sign as first, from and to, then the country; after a = there are three.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/typing.rs"]
mod typing;
use typing::Typing;

static LIST: &[u8] = include_bytes!("prefixes.txt");
const USA: &[u8] = b"USA";
/// By the number in the call sign.
static STATES: [&[u8]; 10] = [
    b"CO IA KS MN MO NE ND SD", b"CT MA ME NH RI VT", b"NJ NY", b"DC DE MD PA", b"AL FL GA KY NC SC TN VA",
    b"AR LA MS NM OK TX", b"CALIFORNIA", b"AZ ID MT NV OR UT WA WY", b"MI OH WV", b"IL IN WI",
];

pub fn country(call: &[u8]) -> Option<&'static [u8]> {
    let &first = call.first()?;
    let inside = |c: Option<&u8>, a: u8, b: u8| c.map_or(false, |c| (a..=b).contains(c));
    LIST.split(|&c| c == b'\n').filter(|l| l.len() > 3).find_map(|l| {
        if l[0] == b'=' {
            let is = first == l[1] && call.get(1) == Some(&l[2]) && inside(call.get(2), l[3], l[4]);
            return is.then(|| &l[5..]);
        }
        let all = l[1] == b'0' && l[2] == b'Z';
        (first == l[0] && (all || inside(call.get(1), l[1], l[2]))).then(|| &l[3..])
    })
}

/// The part of the USA, once its number is there.
pub fn area(call: &[u8]) -> Option<&'static [u8]> {
    let n = call.iter().skip(1).find(|c| c.is_ascii_digit()).map(|c| c - b'0');
    match (call.first()?, call.get(1)?, n) {
        (_, b'L', _) => Some(b"ALASKA"),
        (_, b'H', Some(2)) => Some(b"GUAM"),
        (_, b'H', Some(6 | 7)) => Some(b"HAWAII"),
        (_, b'H', _) => Some(b"PACIFIC ISLANDS"),
        (_, b'P', Some(2)) => Some(b"VIRGIN ISLANDS"),
        (_, b'P', Some(3 | 4)) => Some(b"PUERTO RICO"),
        (_, b'P', _) => Some(b"CARIBBEAN"),
        (_, _, n) => Some(STATES[n? as usize]),
    }
}

struct State {
    call: Typing<8>,
    full: bool,
    dirty: bool,
}

const EMPTY: State = State { call: Typing::new(), full: true, dirty: true };
static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => *s = EMPTY,
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: SINGLE } => {
            match id {
                0..=9 => s.call.press(id),
                KEY_POUND => s.call.back(),
                KEY_MENU => s.call = Typing::new(),
                _ => {}
            }
            s.dirty = true;
        }
        AppEvent::Tick { dt_100us } => s.dirty |= s.call.tick(dt_100us),
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"CALL SIGNS", b"");
        text(api, 8, H - 22, b"PRESS AGAIN: NEXT LETTER", p.dim, p.bg, F6);
        text(api, 8, H - 11, b"# RUB OUT    MENU CLEAR", p.dim, p.bg, F6);
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    let bg = app_theme::row(api, 18, 26, true);
    let call = s.call.text();
    let x = text(api, 10, 22, call, p.text, bg, F9);
    (api.fill_rect)(x + 1, 37, 8, 2, if s.call.open() { p.warn } else { p.accent });
    (api.fill_rect)(8, 50, 150, 48, p.bg);
    if call.is_empty() {
        text(api, 8, 54, b"TYPE A CALL SIGN", p.dim, p.bg, F6);
        return;
    }
    match country(call) {
        Some(name) => {
            text(api, 8, 50, name, p.accent, p.bg, F9);
            if name == USA {
                text(api, 8, 74, area(call).unwrap_or(b"THE NUMBER TELLS WHERE"), p.text, p.bg, F6);
            }
        }
        None if call.len() == 1 => {
            text(api, 8, 54, b"TYPE ONE MORE", p.dim, p.bg, F6);
        }
        None => {
            text(api, 8, 54, b"NO COUNTRY HAS THIS", p.dim, p.bg, F6);
        }
    }
}
