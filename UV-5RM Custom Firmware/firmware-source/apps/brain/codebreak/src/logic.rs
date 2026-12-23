//! CODE BREAKER: find the hidden row of four colors in ten tries. 1-8 pick colors, * takes
//! one back, # checks the row. Green marks are the right color in the right place, yellow
//! ones the right color somewhere else. A color can be there more than once.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../../shell.rs"]
mod shell;
use shell::{Game, Phase, Shell, TALL};

const PEGS: usize = 4;
const TRIES: usize = 10;
const ROW_H: i16 = if TALL { 14 } else { 11 };
const PEG_X: i16 = 17;
const MARK_X: i16 = PEG_X + PEGS as i16 * 15 + 3;
const KEY_X: i16 = if TALL { 109 } else { 124 };
const TOP: i16 = BAR + 2;
/// Each has its number on it, so the colors alone don't matter.
const COLORS: [u16; 8] = [0xF9A6, 0xFD00, 0xFF80, 0x4EC9, 0x2E9C, 0x4C7F, 0xB31F, 0xEF7D];
const INK: u16 = 0x0000;

struct Code {
    secret: [u8; PEGS],
    /// Colors are 1-8, and 0 is an empty place.
    guess: [[u8; PEGS]; TRIES],
    /// Right places and right colors for each checked row.
    marks: [(u8, u8); TRIES],
    row: usize,
    dirty: bool,
}

static mut SHELL: Shell = Shell::new();
static mut GAME: Code = Code {
    secret: [0; PEGS],
    guess: [[0; PEGS]; TRIES],
    marks: [(0, 0); TRIES],
    row: 0,
    dirty: true,
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    unsafe { shell::run(&mut *core::ptr::addr_of_mut!(GAME), &mut *core::ptr::addr_of_mut!(SHELL), api, ev) }
}

pub fn compare(secret: &[u8; PEGS], guess: &[u8; PEGS]) -> (u8, u8) {
    let exact = secret.iter().zip(guess).filter(|(a, b)| a == b).count() as u8;
    let shared: usize = (1..=8)
        .map(|c| secret.iter().filter(|&&s| s == c).count().min(guess.iter().filter(|&&g| g == c).count()))
        .sum();
    (exact, shared as u8 - exact)
}

fn peg(api: &Api, x: i16, y: i16, color: u8) {
    let p = pal();
    if color == 0 {
        (api.fill_rect)(x, y, 13, 10, p.line);
        (api.fill_rect)(x + 1, y + 1, 11, 8, p.bg);
    } else {
        let c = COLORS[color as usize - 1];
        (api.fill_rect)(x, y, 13, 10, c);
        text(api, x + 4, y + 1, &[b'0' + color], INK, c, F5);
    }
}

impl Game for Code {
    const PKG: &'static [u8] = b"BRAIN GAMES";
    const ID: u8 = 3;
    const TITLE: &'static [u8] = b"CODE";
    const HELP: [&'static [u8]; 2] = [b"1-8 PICK * BACK", b"# CHECKS THE ROW"];
    const LEVELS: &'static [&'static [u8]] = &[b"6 COLORS", b"8 COLORS"];

    fn start(&mut self, sh: &mut Shell) {
        let colors = 6 + 2 * sh.level as u32;
        self.secret = core::array::from_fn(|_| 1 + sh.rng.below(colors) as u8);
        self.guess = [[0; PEGS]; TRIES];
        self.row = 0;
        self.dirty = true;
    }

    fn key(&mut self, api: &Api, sh: &mut Shell, id: u8, kind: u8) {
        if kind != PRESS {
            return;
        }
        let row = &mut self.guess[self.row];
        let filled = row.iter().filter(|&&c| c != 0).count();
        match id {
            1..=8 if id <= 6 + 2 * sh.level && filled < PEGS => row[filled] = id,
            KEY_STAR if filled > 0 => row[filled - 1] = 0,
            KEY_POUND if filled == PEGS => {
                let marks = compare(&self.secret, row);
                self.marks[self.row] = marks;
                self.row += 1;
                if marks.0 == PEGS as u8 {
                    let score = (TRIES + 1 - self.row) as u32 * 10 * (sh.level as u32 + 1);
                    sh.end::<Self>(api, true, b"CODE BROKEN!", Some(score), 1500);
                } else if self.row == TRIES {
                    sh.end::<Self>(api, false, b"OUT OF TRIES", None, 3500);
                }
            }
            _ => return,
        }
        self.dirty = true;
    }

    fn draw(&mut self, api: &Api, sh: &Shell, full: bool) {
        let p = pal();
        if full {
            let colors = 6 + 2 * i16::from(sh.level);
            for i in 0..colors {
                peg(api, KEY_X, TOP + i * (ROW_H + 1), i as u8 + 1);
            }
        }
        if !full && !self.dirty {
            return;
        }
        self.dirty = false;
        for (r, row) in self.guess.iter().enumerate() {
            let y = TOP + r as i16 * ROW_H;
            let now = r == self.row && sh.phase == Phase::Playing;
            let number = Num::new(api, r as u32 + 1);
            text_right(api, 13, y + 1, number.as_bytes(), if now { p.accent } else { p.dim }, p.bg, F5);
            for (i, &c) in row.iter().enumerate() {
                peg(api, PEG_X + i as i16 * 15, y, c);
            }
            if r < self.row {
                let (exact, near) = self.marks[r];
                for i in 0..PEGS as u8 {
                    let color = if i < exact {
                        p.ok
                    } else if i < exact + near {
                        p.warn
                    } else {
                        p.card
                    };
                    (api.fill_rect)(MARK_X + i as i16 * 6, y + 3, 5, 5, color);
                }
            }
        }
        // The answer, once it can't help any more.
        if matches!(sh.phase, Phase::Showing | Phase::Over) {
            for (i, &c) in self.secret.iter().enumerate() {
                peg(api, W - 64 + i as i16 * 15, 2, c);
            }
        }
    }
}
