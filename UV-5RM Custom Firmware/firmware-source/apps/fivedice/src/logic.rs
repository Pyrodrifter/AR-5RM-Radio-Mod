//! FIVE DICE: three rolls a turn, thirteen lines to fill. Keep the dice you like.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const LINES: usize = 13;
static NAMES: [&[u8]; LINES] =
    [b"ONES", b"TWOS", b"THREES", b"FOURS", b"FIVES", b"SIXES", b"3 ALIKE", b"4 ALIKE", b"HOUSE", b"4 ROW", b"5 ROW", b"5 ALIKE", b"CHANCE"];
const OPEN: u8 = 0xFF;

/// What the dice are worth on a line.
pub fn points(dice: &[u8; 5], line: usize) -> u8 {
    let mut n = [0u8; 8];
    for &d in dice {
        n[d as usize] += 1;
    }
    let sum = dice.iter().sum::<u8>();
    let most = n.iter().copied().max().unwrap_or(0);
    let mut row = 0;
    let mut longest = 0;
    for v in n {
        row = if v > 0 { row + 1 } else { 0 };
        longest = longest.max(row);
    }
    let when = |on: bool, v: u8| if on { v } else { 0 };
    match line {
        0..=5 => n[line + 1] * (line as u8 + 1),
        6 => when(most >= 3, sum),
        7 => when(most >= 4, sum),
        8 => when(n.contains(&3) && n.contains(&2) || most == 5, 25),
        9 => when(longest >= 4, 30),
        10 => when(longest >= 5, 40),
        11 => when(most == 5, 50),
        _ => sum,
    }
}

struct State {
    ready: bool,
    dice: [u8; 5],
    keep: [bool; 5],
    /// Rolls made in this turn.
    rolls: u8,
    card: [u8; LINES],
    at: usize,
    rng: Rng,
    full: bool,
    dirty: bool,
}

const EMPTY: State =
    State { ready: true, dice: [1; 5], keep: [false; 5], rolls: 0, card: [OPEN; LINES], at: 0, rng: Rng::new(), full: true, dirty: true };
static mut STATE: State = EMPTY;

/// For the tests: the dice, the rolls, the card and the line you're on.
#[allow(dead_code)]
pub fn now() -> ([u8; 5], u8, [u8; LINES], usize, [bool; 5]) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    (s.dice, s.rolls, s.card, s.at, s.keep)
}

/// 63 or more in the upper lines give 35.
pub fn total(card: &[u8; LINES]) -> (u32, bool) {
    let sum = |c: &[u8]| c.iter().filter(|&&v| v != OPEN).map(|&v| v as u32).sum::<u32>();
    let more = sum(&card[..6]) >= 63;
    (sum(card) + if more { 35 } else { 0 }, more)
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => *s = EMPTY,
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS } => {
            s.dirty = true;
            if s.ready {
                (s.ready, s.full) = (false, true);
                return AppResult::Continue;
            }
            let over = !s.card.contains(&OPEN);
            match id {
                KEY_MENU if over => {
                    let rng = Rng(s.rng.0);
                    *s = State { ready: false, rng, ..EMPTY };
                }
                _ if over => {}
                1..=5 if (1..3).contains(&s.rolls) => s.keep[id as usize - 1] ^= true,
                0 | KEY_STAR if s.rolls < 3 => {
                    s.rng.seed(api);
                    for i in 0..5 {
                        if !s.keep[i] {
                            s.dice[i] = s.rng.below(6) as u8 + 1;
                        }
                    }
                    s.rolls += 1;
                    if s.rolls == 3 {
                        s.keep = [false; 5];
                    }
                }
                KEY_UP => s.at = (s.at + LINES - 1) % LINES,
                KEY_DOWN => s.at = (s.at + 1) % LINES,
                KEY_MENU if s.rolls > 0 && s.card[s.at] == OPEN => {
                    s.card[s.at] = points(&s.dice, s.at);
                    (s.rolls, s.keep) = (0, [false; 5]);
                    s.full = !s.card.contains(&OPEN);
                }
                _ => {}
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let (sum, more) = total(&s.card);
    let full = core::mem::replace(&mut s.full, false);
    if full {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    title(api, b"FIVE DICE", Num::new(api, sum).as_bytes());
    for i in 0..5 {
        let x = 6 + i as i16 * 23;
        let (bg, ink) = if s.rolls == 0 { (p.card_hi, p.card_hi) } else if s.keep[i] { (p.accent, p.bg) } else { (p.text, p.bg) };
        (api.fill_rect)(x, 17, 19, 19, bg);
        let rows: [u16; 6] = [0o020, 0o104, 0o124, 0o505, 0o525, 0o555];
        for k in 0..9 {
            if rows[s.dice[i] as usize - 1] >> k & 1 != 0 {
                (api.fill_rect)(x + 2 + k % 3 * 6, 19 + k / 3 * 6, 3, 3, ink);
            }
        }
    }
    (api.fill_rect)(122, 17, 38, 19, p.bg);
    let (top, low): (&[u8], &[u8]) = match s.rolls {
        0 => (b"0", b"ROLL"),
        3 => (b"MENU", b"WRITE"),
        _ => (b"0 ROLL", b"AGAIN"),
    };
    text(api, 122, 17, top, p.ok, p.bg, F6);
    text(api, 122, 27, low, p.dim, p.bg, F6);
    for i in 0..LINES {
        let (col, row) = if i < 6 { (0, i) } else { (1, i - 6) };
        let (x, y) = (3 + col * 79, 41 + row as i16 * 12);
        let bg = if i == s.at { p.card_hi } else { p.bg };
        (api.fill_rect)(x, y, 75, 11, bg);
        let done = s.card[i] != OPEN;
        text(api, x + 3, y + 1, NAMES[i], if done { p.dim } else { p.text }, bg, F6);
        if done || s.rolls > 0 {
            // In color: what it would be worth now.
            let v = if done { s.card[i] } else { points(&s.dice, i) };
            text_right(api, x + 73, y + 1, Num::new(api, v as u32).as_bytes(), if done { p.text } else { p.accent }, bg, F6);
        }
    }
    (api.fill_rect)(3, 113, 75, 11, p.bg);
    text(api, 6, 114, b"63: +35", if more { p.ok } else { p.dim }, p.bg, F6);
    if s.ready {
        panel(api, &[(b"0 ROLLS, 3 TIMES A TURN", p.text), (b"1-5 KEEP A DIE", p.text), (b"ARROWS CHOOSE A LINE", p.text), (b"MENU WRITES IT DOWN", p.text), (b"ANY KEY STARTS", p.dim)]);
    } else if !s.card.contains(&OPEN) {
        let line = Line::new().n(api, sum).s(b" POINTS");
        panel(api, &[(line.as_bytes(), p.ok), (b"MENU AGAIN", p.dim)]);
    }
}
