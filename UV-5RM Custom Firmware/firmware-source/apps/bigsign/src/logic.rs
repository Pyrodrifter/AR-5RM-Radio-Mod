//! BIG SIGN: your words as large as the screen, to show to somebody far away or through a
//! window. Long ones run across. The light stays on.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/clip.rs"]
mod clip;
#[path = "../../folder/typing.rs"]
mod typing;
use typing::Typing;

const MOST: usize = 24;
/// The size of a dot of the big letters, which are 5 dots wide and 7 high.
const DOT: i32 = 14;
const TOP: i16 = 15;
const STEP: u32 = 200;

static READY: [&[u8]; 8] = [b"HELP", b"SOS", b"OK", b"STOP", b"THIS WAY", b"WAIT HERE", b"CALL ME ON CH 1", b"THANK YOU"];
/// Letters and what's behind them.
static INKS: [(u16, u16); 4] = [(0xFFFF, 0x0000), (0x0000, 0xFFFF), (0xFFE0, 0xC000), (0xF800, 0x0000)];

/// Five columns for each, the top dot in the lowest bit.
static LETTERS: [[u8; 5]; 26] = [
    [0x7E, 0x11, 0x11, 0x11, 0x7E], [0x7F, 0x49, 0x49, 0x49, 0x36], [0x3E, 0x41, 0x41, 0x41, 0x22], [0x7F, 0x41, 0x41, 0x22, 0x1C],
    [0x7F, 0x49, 0x49, 0x49, 0x41], [0x7F, 0x09, 0x09, 0x09, 0x01], [0x3E, 0x41, 0x49, 0x49, 0x7A], [0x7F, 0x08, 0x08, 0x08, 0x7F],
    [0x00, 0x41, 0x7F, 0x41, 0x00], [0x20, 0x40, 0x41, 0x3F, 0x01], [0x7F, 0x08, 0x14, 0x22, 0x41], [0x7F, 0x40, 0x40, 0x40, 0x40],
    [0x7F, 0x02, 0x0C, 0x02, 0x7F], [0x7F, 0x04, 0x08, 0x10, 0x7F], [0x3E, 0x41, 0x41, 0x41, 0x3E], [0x7F, 0x09, 0x09, 0x09, 0x06],
    [0x3E, 0x41, 0x51, 0x21, 0x5E], [0x7F, 0x09, 0x19, 0x29, 0x46], [0x46, 0x49, 0x49, 0x49, 0x31], [0x01, 0x01, 0x7F, 0x01, 0x01],
    [0x3F, 0x40, 0x40, 0x40, 0x3F], [0x1F, 0x20, 0x40, 0x20, 0x1F], [0x3F, 0x40, 0x38, 0x40, 0x3F], [0x63, 0x14, 0x08, 0x14, 0x63],
    [0x07, 0x08, 0x70, 0x08, 0x07], [0x61, 0x51, 0x49, 0x45, 0x43],
];
/// - . / and the digits, as they follow each other in ASCII, and the colon.
static OTHERS: [[u8; 5]; 14] = [
    [0x08, 0x08, 0x08, 0x08, 0x08], [0x00, 0x60, 0x60, 0x00, 0x00], [0x20, 0x10, 0x08, 0x04, 0x02], [0x3E, 0x51, 0x49, 0x45, 0x3E],
    [0x00, 0x42, 0x7F, 0x40, 0x00], [0x42, 0x61, 0x51, 0x49, 0x46], [0x21, 0x41, 0x45, 0x4B, 0x31], [0x18, 0x14, 0x12, 0x7F, 0x10],
    [0x27, 0x45, 0x45, 0x45, 0x39], [0x3C, 0x4A, 0x49, 0x49, 0x30], [0x01, 0x71, 0x09, 0x05, 0x03], [0x36, 0x49, 0x49, 0x49, 0x36],
    [0x06, 0x49, 0x49, 0x29, 0x1E], [0x00, 0x36, 0x36, 0x00, 0x00],
];

struct State {
    words: Typing<MOST>,
    /// One of the ready ones, until something is typed.
    ready: usize,
    show: bool,
    hold: bool,
    ink: usize,
    speed: i32,
    /// How far the words have run, and how far on the screen.
    at: i32,
    drawn: i32,
    time: u32,
    full: bool,
    dirty: bool,
}

const EMPTY: State = State {
    words: Typing::new(), ready: 0, show: false, hold: false, ink: 0, speed: 2, at: 0, drawn: 0, time: 0, full: true, dirty: true,
};
static mut STATE: State = EMPTY;

fn words(s: &State) -> &[u8] {
    if s.words.text().is_empty() { READY[s.ready] } else { s.words.text() }
}

/// The dots of a column of the words, the top one in the lowest bit.
fn column(words: &[u8], at: i32) -> u8 {
    if at < 0 || at % 6 == 5 {
        return 0;
    }
    let of = |c: u8| match c {
        b'A'..=b'Z' => &LETTERS[(c - b'A') as usize],
        b'-'..=b':' => &OTHERS[(c - b'-') as usize],
        _ => &[0; 5],
    };
    words.get(at as usize / 6).map_or(0, |&c| of(c)[at as usize % 6])
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => *s = EMPTY,
        AppEvent::Leave => (api.set_backlight_hold)(false),
        AppEvent::Key { id, kind: SINGLE } if s.show => match id {
            KEY_EXIT | KEY_MENU => {
                (s.show, s.full) = (false, true);
                (api.set_backlight_hold)(false);
            }
            KEY_STAR => (s.ink, s.full) = ((s.ink + 1) % INKS.len(), true),
            KEY_UP => s.speed = (s.speed + 1).min(4),
            KEY_DOWN => s.speed = (s.speed - 1).max(1),
            5 => s.hold = !s.hold,
            _ => {}
        },
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: SINGLE } => {
            match id {
                0..=9 => s.words.press(id),
                KEY_POUND => s.words.back(),
                KEY_STAR => s.words = Typing::new(),
                KEY_UP | KEY_DOWN => {
                    let n = READY.len();
                    s.ready = if id == KEY_UP { s.ready + n - 1 } else { s.ready + 1 } % n;
                    s.words = Typing::new();
                }
                _ => {
                    // Two letters fit. More come in from the right.
                    let still = words(s).len() <= 2;
                    let wide = words(s).len() as i32 * 6 - 1;
                    s.at = if still { -(W as i32 - wide * DOT) / 2 } else { -(W as i32) };
                    (s.show, s.hold, s.full, s.time) = (true, still, true, 0);
                    (api.set_backlight_hold)(true);
                }
            }
            s.dirty = true;
        }
        AppEvent::Tick { dt_100us } if s.show => {
            s.time = (s.time + dt_100us).min(STEP * 3);
            while s.time >= STEP {
                s.time -= STEP;
                if !s.hold {
                    s.at += s.speed;
                    if s.at >= words(s).len() as i32 * 6 * DOT {
                        s.at = -(W as i32);
                    }
                }
            }
        }
        AppEvent::Tick { dt_100us } => s.dirty |= s.words.tick(dt_100us),
        AppEvent::Draw if s.show => run(api, s),
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn run(api: &Api, s: &mut State) {
    let (ink, back) = INKS[s.ink];
    let moved = s.at - s.drawn;
    let all = core::mem::replace(&mut s.full, false) || moved < 0;
    if all {
        (api.fill_rect)(0, 0, W as u16, H as u16, back);
    } else if moved == 0 {
        return;
    }
    // Only the left edge of each column changes when the words move.
    let wide = if all { DOT } else { moved.min(DOT) } as i16;
    let first = s.at.div_euclid(DOT);
    for c in first..first + W as i32 / DOT + 2 {
        let (now, was) = (column(words(s), c), if all { 0 } else { column(words(s), c - 1) });
        for row in 0..7 {
            let on = now >> row & 1;
            if on != was >> row & 1 {
                clip::fill(api, 0, (c * DOT - s.at) as i16, TOP + row * DOT as i16, wide, DOT as i16, if on != 0 { ink } else { back });
            }
        }
    }
    s.drawn = s.at;
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"BIG SIGN", b"");
        for (i, line) in [b"0-9 TYPE   # BACK" as &[u8], b"ARROWS READY WORDS", b"MENU SHOW IT", b"THEN * COLORS, 5 HOLD,", b"ARROWS SPEED"].into_iter().enumerate() {
            text(api, 8, 68 + i as i16 * 11, line, if i == 2 { p.text } else { p.dim }, p.bg, F6);
        }
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    (api.fill_rect)(4, 20, 152, 42, p.card);
    let (line, rest) = words(s).split_at(words(s).len().min(16));
    text(api, 8, 23, line, p.accent, p.card, F9);
    let end = text(api, 8, 42, rest, p.accent, p.card, F9);
    if s.words.open() {
        let (x, y) = if rest.is_empty() { (8 + line.len() as i16 * 9, 39) } else { (end, 58) };
        (api.fill_rect)(x - 9, y, 8, 2, p.text);
    }
}
