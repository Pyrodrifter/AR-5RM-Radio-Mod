//! SEA FLAGS: the signal flags of ships, and what each says when it flies alone
//! (International Code of Signals). The number keys go to a letter, as when typing.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/wrap.rs"]
mod wrap;

const SIZE: i16 = 60;

pub static FLAGS: [(&[u8], &[u8]); 26] = [
    (b"ALFA", b"I HAVE A DIVER DOWN. KEEP WELL CLEAR AT SLOW SPEED"),
    (b"BRAVO", b"I AM LOADING, UNLOADING OR CARRYING DANGEROUS GOODS"),
    (b"CHARLIE", b"YES"),
    (b"DELTA", b"KEEP CLEAR OF ME. I AM MANEUVERING WITH DIFFICULTY"),
    (b"ECHO", b"I AM ALTERING MY COURSE TO STARBOARD"),
    (b"FOXTROT", b"I AM DISABLED. COMMUNICATE WITH ME"),
    (b"GOLF", b"I NEED A PILOT. FISHING BOATS: I AM HAULING NETS"),
    (b"HOTEL", b"I HAVE A PILOT ON BOARD"),
    (b"INDIA", b"I AM ALTERING MY COURSE TO PORT"),
    (b"JULIETT", b"I AM ON FIRE OR LEAKING DANGEROUS CARGO. KEEP WELL CLEAR OF ME"),
    (b"KILO", b"I WISH TO COMMUNICATE WITH YOU"),
    (b"LIMA", b"STOP YOUR VESSEL INSTANTLY"),
    (b"MIKE", b"MY VESSEL IS STOPPED AND MAKING NO WAY THROUGH THE WATER"),
    (b"NOVEMBER", b"NO"),
    (b"OSCAR", b"MAN OVERBOARD"),
    (b"PAPA", b"IN HARBOR: ALL ON BOARD, WE ARE ABOUT TO SAIL"),
    (b"QUEBEC", b"MY VESSEL IS HEALTHY AND I ASK TO ENTER PORT"),
    (b"ROMEO", b"NO MEANING ON ITS OWN"),
    (b"SIERRA", b"MY ENGINES ARE GOING ASTERN"),
    (b"TANGO", b"KEEP CLEAR OF ME. FISHING BOATS: PAIR TRAWLING"),
    (b"UNIFORM", b"YOU ARE RUNNING INTO DANGER"),
    (b"VICTOR", b"I NEED ASSISTANCE"),
    (b"WHISKEY", b"I NEED MEDICAL ASSISTANCE"),
    (b"XRAY", b"STOP WHAT YOU ARE DOING AND WATCH FOR MY SIGNALS"),
    (b"YANKEE", b"I AM DRAGGING MY ANCHOR"),
    (b"ZULU", b"I NEED A TUG. FISHING BOATS: I AM SHOOTING NETS"),
];

/// The first letter on each number key.
static KEYS: [u8; 8] = [0, 3, 6, 9, 12, 15, 19, 22];

/// The color of a dot of a flag: White, blacK, Red, Blue, Yellow, or space outside it.
pub fn dot(flag: usize, x: i16, y: i16) -> u8 {
    let pick = |on: bool, a: u8, b: u8| if on { a } else { b };
    // How far from the edge, for squares in squares.
    let deep = x.min(y).min(SIZE - 1 - x).min(SIZE - 1 - y);
    let cross = (x - 30).abs() < 6 || (y - 30).abs() < 6;
    let saltire = (x - y).abs() < 8 || (x + y - SIZE + 1).abs() < 8;
    let (left, top) = (x < 30, y < 30);
    let round = (x - 30) * (x - 30) + (y - 30) * (y - 30) < 14 * 14;
    match b'A' + flag as u8 {
        b'A' | b'B' if x > 40 + (y - 30).abs() * 2 / 3 => b' ',
        b'A' => pick(left, b'W', b'B'),
        b'B' => b'R',
        b'C' => b"BWRWB"[y as usize / 12],
        b'D' => pick((15..45).contains(&y), b'B', b'Y'),
        b'E' => pick(top, b'B', b'R'),
        b'F' => pick((x - 30).abs() + (y - 30).abs() <= 30, b'R', b'W'),
        b'G' => pick(x / 10 % 2 == 0, b'Y', b'B'),
        b'H' => pick(left, b'W', b'R'),
        b'I' => pick(round, b'K', b'Y'),
        b'J' => pick((20..40).contains(&y), b'W', b'B'),
        b'K' => pick(left, b'Y', b'B'),
        b'L' => pick(left == top, b'Y', b'K'),
        b'M' => pick(saltire, b'W', b'B'),
        b'N' => pick((x / 15 + y / 15) % 2 == 0, b'B', b'W'),
        b'O' => pick(x < y, b'Y', b'R'),
        b'P' => pick(deep >= 20, b'W', b'B'),
        b'Q' => b'Y',
        b'R' => pick(cross, b'Y', b'R'),
        b'S' => pick(deep >= 20, b'B', b'W'),
        b'T' => b"RWB"[x as usize / 20],
        b'U' => pick(left == top, b'R', b'W'),
        b'V' => pick(saltire, b'R', b'W'),
        b'W' => pick(deep >= 20, b'R', pick(deep >= 10, b'W', b'B')),
        b'X' => pick(cross, b'B', b'W'),
        b'Y' => pick((x + y) / 12 % 2 == 0, b'Y', b'R'),
        // Z: four triangles that meet in the middle.
        _ => match (x > y, x + y < SIZE) {
            (true, true) => b'Y',
            (false, true) => b'K',
            (false, false) => b'R',
            _ => b'B',
        },
    }
}

struct State {
    at: usize,
    full: bool,
}

static mut STATE: State = State { at: 0, full: true };

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => (s.at, s.full) = (0, true),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS | REPEAT } => {
            s.at = match id {
                KEY_UP => (s.at + 25) % 26,
                KEY_DOWN | KEY_MENU => (s.at + 1) % 26,
                2..=9 => {
                    let first = KEYS[id as usize - 2] as usize;
                    let end = if id == 9 { 26 } else { KEYS[id as usize - 1] as usize };
                    // Again goes to the key's next letter.
                    if (first..end - 1).contains(&s.at) { s.at + 1 } else { first }
                }
                _ => return AppResult::Continue,
            };
            s.full = true;
        }
        AppEvent::Draw if s.full => {
            s.full = false;
            draw(api, s.at);
        }
        _ => {}
    }
    AppResult::Continue
}

fn draw(api: &Api, at: usize) {
    let p = pal();
    (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
    title(api, b"SEA FLAGS", b"");
    let (left, top) = (8, 19);
    for y in 0..SIZE {
        let mut from = 0;
        while from < SIZE {
            let c = dot(at, from, y);
            let mut to = from + 1;
            while to < SIZE && dot(at, to, y) == c {
                to += 1;
            }
            let color = match c {
                b'W' => 0xFFFF,
                b'K' => 0x0000,
                b'R' => 0xD104,
                b'B' => 0x0A76,
                b'Y' => 0xFE80,
                _ => p.bg,
            };
            (api.fill_rect)(left + from, top + y, (to - from) as u16, 1, color);
            from = to;
        }
    }
    // The pole.
    (api.fill_rect)(left - 3, top - 2, 2, SIZE as u16 + 4, p.dim);
    let (name, words) = FLAGS[at];
    text(api, 80, 26, &[b'A' + at as u8], p.accent, p.bg, F9);
    text(api, 80, 48, name, p.text, p.bg, F6);
    text(api, 80, 66, b"2-9 LETTER", p.dim, p.bg, F6);
    wrap::wrapped(api, 6, 84, 25, words, p.text, p.bg);
}
