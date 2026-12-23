//! MORSE PRACTICE: the 5 key is a straight key. In the lesson you send the letter it shows,
//! and in free practice it writes down whatever you send. It's silent and never transmits.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../code.rs"]
mod code;
use code::marks;

const TALL: bool = H > W;
/// The order people usually learn them in, simple ones first.
const ORDER: &[u8; 36] = b"ETIANMSURWDKGOHVFLPJBXCYZQ1234567890";
const START_WITH: u8 = 4;
/// This many right in a row adds a letter.
const STEP_UP: u8 = 6;
const KEEP: usize = 2 * (W as usize - 12) / 9;
const LETTER_Y: i16 = BAR + 8;
const SENT_Y: i16 = if TALL { 74 } else { 56 };
const INFO_Y: i16 = SENT_Y + 18;

struct State {
    lesson: bool,
    /// Words a minute. A dot is 1200 ms divided by this.
    speed: u32,
    known: u8,
    target: u8,
    right: u8,
    total: u32,
    /// The letter being sent, as in `code`.
    now: u8,
    down: bool,
    since: u32,
    spaced: bool,
    text: [u8; KEEP],
    len: usize,
    note: &'static [u8],
    good: bool,
    rng: Rng,
    full: bool,
    dirty: bool,
    lamp: bool,
}

static mut STATE: State = State {
    lesson: true,
    speed: 8,
    known: START_WITH,
    target: b'E',
    right: 0,
    total: 0,
    now: 1,
    down: false,
    since: 0,
    spaced: true,
    text: [b' '; KEEP],
    len: 0,
    note: b"",
    good: true,
    rng: Rng::new(),
    full: true,
    dirty: true,
    lamp: false,
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    let now = (api.uptime_100us)();
    match ev {
        AppEvent::Enter => {
            s.rng.seed(api);
            s.full = true;
            s.since = now;
            (api.set_backlight_hold)(true);
        }
        AppEvent::Leave => (api.set_backlight_hold)(false),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => {
            (api.set_backlight_hold)(false);
            return to_menu(api, 0);
        }
        AppEvent::Key { id: 5, kind: PRESS } => {
            s.down = true;
            s.since = now;
            s.lamp = true;
        }
        AppEvent::Key { id: 5, kind: RELEASE } if s.down => {
            s.down = false;
            // Halfway between a dot and a dash decides.
            let dash = now.wrapping_sub(s.since) > 2 * s.dot();
            // Seven marks are already more than any letter has.
            if s.now < 0x80 {
                s.now = s.now << 1 | u8::from(dash);
            }
            s.since = now;
            s.spaced = false;
            s.lamp = true;
            s.dirty = true;
        }
        AppEvent::Key { id, kind: PRESS } => {
            match id {
                KEY_UP => s.speed = (s.speed + 1).min(20),
                KEY_DOWN => s.speed = (s.speed - 1).max(4),
                KEY_MENU => {
                    s.lesson = !s.lesson;
                    s.full = true;
                    s.note = b"";
                }
                KEY_STAR => {
                    s.len = 0;
                    s.right = 0;
                }
                KEY_POUND if s.lesson => next(s),
                _ => return AppResult::Continue,
            }
            s.now = 1;
            s.dirty = true;
        }
        AppEvent::Tick { .. } if !s.down => {
            let quiet = now.wrapping_sub(s.since);
            if s.now > 1 && quiet > 3 * s.dot() {
                finish(s);
            } else if s.now == 1 && !s.spaced && quiet > 7 * s.dot() {
                s.spaced = true;
                if !s.lesson {
                    write(s, b' ');
                }
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

impl State {
    /// One dot, in 100 us.
    fn dot(&self) -> u32 {
        12_000 / self.speed
    }
}

fn next(s: &mut State) {
    let old = s.target;
    while s.target == old {
        s.target = ORDER[s.rng.below(s.known as u32) as usize];
    }
}

fn write(s: &mut State, c: u8) {
    if s.len == KEEP {
        // Starts again on a clear line instead of scrolling.
        s.len = 0;
    }
    s.text[s.len] = c;
    s.len += 1;
    s.dirty = true;
}

fn finish(s: &mut State) {
    let sent = ORDER.iter().copied().find(|&c| marks(c) == s.now).unwrap_or(b'?');
    s.now = 1;
    write(s, sent);
    if !s.lesson {
        return;
    }
    s.good = sent == s.target;
    if s.good {
        s.right += 1;
        s.total += 1;
        s.note = b"RIGHT";
        if s.right == STEP_UP {
            s.right = 0;
            if (s.known as usize) < ORDER.len() {
                s.known += 1;
                s.target = ORDER[s.known as usize - 1];
                s.note = b"A NEW LETTER";
                return;
            }
        }
        next(s);
    } else {
        s.right = 0;
        s.note = b"TRY AGAIN";
    }
}

/// Draws a letter's dots and dashes, and returns how wide they are.
fn draw_marks(api: &Api, x: i16, y: i16, marks: u8, color: u16) {
    let mut x = x;
    for i in (0..7 - marks.leading_zeros() as i16).rev() {
        let w = if marks >> i & 1 != 0 { 15 } else { 5 };
        (api.fill_rect)(x, y, w as u16, 5, color);
        x += w + 5;
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, BAR, W as u16, (H - BAR) as u16, p.bg);
        bar(api, if s.lesson { b"LESSON" } else { b"FREE KEYING" });
        let hint: &[u8] = if s.lesson { b"MENU FREE  # SKIP" } else { b"MENU LESSON" };
        text(api, 6, H - 24, b"5 KEY   * CLEAR", p.dim, p.bg, F6);
        text(api, 6, H - 12, hint, p.dim, p.bg, F6);
        s.dirty = true;
        s.lamp = true;
    }
    if core::mem::replace(&mut s.lamp, false) {
        (api.fill_rect)(W - 16, BAR + 6, 10, 10, if s.down { p.warn } else { p.card });
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    (api.fill_rect)(W - 48, 0, 48, BAR as u16, p.card);
    let speed = Line::new().n(api, s.speed).s(b" WPM");
    text_right(api, W - 4, 2, speed.as_bytes(), p.text, p.card, F6);
    if s.lesson {
        (api.fill_rect)(0, LETTER_Y, W as u16 - 18, 20, p.bg);
        text(api, 8, LETTER_Y, &[s.target], p.accent, p.bg, F9);
        draw_marks(api, 30, LETTER_Y + 7, marks(s.target), p.dim);
    } else {
        text(api, 8, LETTER_Y, b"SEND ANYTHING", p.dim, p.bg, F6);
    }
    // What's being sent, while it's being sent.
    (api.fill_rect)(0, SENT_Y - 10, W as u16, 7, p.bg);
    draw_marks(api, 8, SENT_Y - 9, s.now, p.warn);
    (api.fill_rect)(0, SENT_Y, W as u16, 18, p.bg);
    let half = KEEP / 2;
    let from = if s.len > half { s.len - half } else { 0 };
    text(api, 6, SENT_Y, &s.text[from..s.len], p.text, p.bg, F9);
    (api.fill_rect)(0, INFO_Y, W as u16, 10, p.bg);
    if s.lesson {
        text(api, 6, INFO_Y, s.note, if s.good { p.ok } else { p.alert }, p.bg, F6);
        let score = Line::new().n(api, s.known as u32).s(b"/36");
        text_right(api, W - 6, INFO_Y, score.as_bytes(), p.dim, p.bg, F6);
    }
}
