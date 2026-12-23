//! SECRET WORD: guess a radio word letter by letter, before the mast falls down.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

/// Up to 11 letters each.
pub static WORDS: &[u8] = b"ANTENNA REPEATER SQUELCH CHANNEL FREQUENCY BATTERY SPEAKER MICROPHONE TRANSMIT RECEIVER \
SCANNER HANDHELD MOBILE TOWER BEACON SATELLITE EMERGENCY MARINE AIRCRAFT RAILROAD WEATHER STATIC SIGNAL NOISE \
FILTER CRYSTAL TUNER DIPOLE YAGI GROUND COAX CONNECTOR SOLDER RESISTOR CAPACITOR INDUCTOR DIODE TRANSISTOR AMPLIFIER \
VOLTAGE CURRENT WATTAGE MODULATION SIDEBAND CARRIER BANDWIDTH HARMONIC RESONANCE IMPEDANCE FEEDLINE SPECTRUM \
WATERFALL OPERATOR LICENSE CALLSIGN CONTEST LOGBOOK ALPHABET MORSE TELEGRAPH MARCONI TESLA HERTZ IONOSPHERE \
PROPAGATION SUNSPOT AURORA METEOR FOXHUNT SIMPLEX DUPLEX OFFSET TONE PRIVACY VOLUME DISPLAY KEYPAD FIRMWARE";
/// Wrong guesses you have.
const TRIES: u32 = 7;
const LETTERS_Y: i16 = 82;

struct State {
    word: &'static [u8],
    /// A bit for each letter tried.
    tried: u32,
    at: u8,
    won: u32,
    played: u32,
    rng: Rng,
    full: bool,
    dirty: bool,
}

static mut STATE: State =
    State { word: b"", tried: 0, at: 0, won: 0, played: 0, rng: Rng::new(), full: true, dirty: true };

fn state() -> &'static mut State {
    unsafe { &mut *core::ptr::addr_of_mut!(STATE) }
}

/// For the tests: the word, and the letter the cursor is on.
#[allow(dead_code)]
pub fn word() -> &'static [u8] {
    state().word
}

#[allow(dead_code)]
pub fn cursor() -> u8 {
    state().at
}

impl State {
    fn letters(&self) -> u32 {
        self.word.iter().fold(0, |b, c| b | 1 << (c - b'A'))
    }

    fn wrong(&self) -> u32 {
        (self.tried & !self.letters()).count_ones()
    }

    fn right(&self) -> bool {
        self.letters() & !self.tried == 0
    }

    fn over(&self) -> bool {
        self.right() || self.wrong() >= TRIES
    }
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = state();
    match ev {
        AppEvent::Enter => {
            (s.rng, s.word) = (Rng::new(), b"");
            (s.won, s.played) = (0, 0);
            next(api, s);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: KEY_MENU, kind: PRESS } if s.over() => next(api, s),
        AppEvent::Key { id: 5 | KEY_MENU, kind: PRESS } if !s.over() && s.tried >> s.at & 1 == 0 => {
            s.tried |= 1 << s.at;
            s.dirty = true;
            if s.over() {
                s.played += 1;
                s.won += u32::from(s.right());
                s.full = true;
            }
        }
        AppEvent::Key { id, kind: PRESS | REPEAT } if !s.over() => {
            s.at = match Dir::of_key(id) {
                Some(Dir::Up | Dir::Down) => (s.at + 13) % 26,
                Some(Dir::Left) => (s.at + 25) % 26,
                Some(Dir::Right) => (s.at + 1) % 26,
                None => s.at,
            };
            s.dirty = true;
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn next(api: &Api, s: &mut State) {
    s.rng.seed(api);
    // From a random place on to the next word, and never the same one twice.
    let was = s.word;
    while s.word == was {
        let n = WORDS.iter().filter(|&&c| c == b' ').count() as u32 + 1;
        s.word = WORDS.split(|&c| c == b' ').nth(s.rng.below(n) as usize).unwrap_or(b"RADIO");
    }
    (s.tried, s.at, s.full) = (0, 0, true);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let over = s.over();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        let score = Line::new().n(api, s.won).s(b" OF ").n(api, s.played);
        title(api, b"SECRET WORD", score.as_bytes());
        let (say, color): (&[u8], u16) = match (over, s.right()) {
            (false, _) => (b"2 4 6 8 MOVE  5 GUESS", p.dim),
            (_, true) => (b"RIGHT!  MENU NEXT", p.ok),
            _ => (b"IT WAS THIS  MENU NEXT", p.alert),
        };
        text_center(api, W / 2, H - 11, say, color, p.bg, F6);
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    // The mast loses a piece with each wrong guess, from the top.
    let left = TRIES.saturating_sub(s.wrong()) as i16;
    for i in 0..TRIES as i16 {
        let (y, wide) = (46 - i * 4, 11 - i);
        let color = if i >= left { p.bg } else if left <= 2 { p.alert } else { p.accent };
        (api.fill_rect)(142 - wide, y, wide as u16 * 2, 3, color);
    }
    (api.fill_rect)(128, 50, 28, 1, p.line);
    text(api, 8, 24, b"TRIES LEFT", p.dim, p.bg, F6);
    text(api, 8, 36, Num::new(api, left as u32).as_bytes(), p.text, p.bg, F6);
    let x = W / 2 - s.word.len() as i16 * 13 / 2;
    for (i, &c) in s.word.iter().enumerate() {
        let x = x + i as i16 * 13;
        let known = s.tried >> (c - b'A') & 1 != 0;
        (api.fill_rect)(x + 1, 73, 11, 1, p.dim);
        if known || over {
            text(api, x + 2, 55, &[c], if known { p.text } else { p.alert }, p.bg, F9);
        }
    }
    for i in 0..26 {
        let (x, y) = (3 + i % 13 * 12, LETTERS_Y + i / 13 * 15);
        let (tried, on) = (s.tried >> i & 1 != 0, i == s.at as i16 && !over);
        let bg = if on { p.accent } else { p.bg };
        let ink = if tried { p.card_hi } else if on { p.bg } else { p.text };
        (api.fill_rect)(x, y, 11, 13, bg);
        text(api, x + 3, y + 2, &[b'A' + i as u8], ink, bg, F6);
    }
}
