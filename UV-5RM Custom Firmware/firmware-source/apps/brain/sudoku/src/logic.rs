//! SUDOKU: 1-9 write, 0 rubs out, the arrows move up and down, * and # left and right.
//! The puzzles are stored, and turned, swapped and renumbered so they always look new.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

mod puzzles;
#[path = "../../../shell.rs"]
mod shell;
use puzzles::{GIVEN, PUZZLES};
use shell::{Game, Phase, Shell, TALL};

const PER_LEVEL: usize = 6;
const CELL: i16 = if TALL { 13 } else { 12 };
const LEFT: i16 = if TALL { 4 } else { 6 };
const TOP: i16 = BAR + 2;
const SIZE: i16 = 9 * CELL + 1;
const UNSEEN: u8 = 0xFF;

struct Sudoku {
    /// 0 for an empty square.
    cell: [u8; 81],
    given: [bool; 81],
    cur: u8,
    time: u32,
    drawn: [u8; 81],
    drawn_left: [u8; 9],
    drawn_secs: u32,
}

static mut SHELL: Shell = Shell::new();
static mut GAME: Sudoku = Sudoku {
    cell: [0; 81],
    given: [false; 81],
    cur: 40,
    time: 0,
    drawn: [UNSEEN; 81],
    drawn_left: [UNSEEN; 9],
    drawn_secs: 0,
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    unsafe { shell::run(&mut *core::ptr::addr_of_mut!(GAME), &mut *core::ptr::addr_of_mut!(SHELL), api, ev) }
}

/// The board, for the PC simulator's tests.
#[cfg(not(target_os = "none"))]
pub fn cells() -> [u8; 81] {
    unsafe { (*core::ptr::addr_of!(GAME)).cell }
}

/// Rows, columns or digits in a new order that keeps the threes together.
fn shuffled(rng: &mut Rng) -> [u8; 9] {
    let mut out = [0u8; 9];
    let bands = three(rng);
    for b in 0..3 {
        let inside = three(rng);
        for i in 0..3 {
            out[b * 3 + i] = bands[b] * 3 + inside[i];
        }
    }
    out
}

fn three(rng: &mut Rng) -> [u8; 3] {
    let mut v = [0, 1, 2];
    v.swap(2, rng.below(3) as usize);
    v.swap(1, rng.below(2) as usize);
    v
}

impl Sudoku {
    /// Whether the same digit is in this square's row, column or box.
    fn clash(&self, i: usize) -> bool {
        let d = self.cell[i];
        d != 0
            && (0..81).any(|j| {
                j != i
                    && self.cell[j] == d
                    && (j / 9 == i / 9 || j % 9 == i % 9 || (j / 27 == i / 27 && j % 9 / 3 == i % 9 / 3))
            })
    }

    fn left(&self, digit: u8) -> u8 {
        9u8.saturating_sub(self.cell.iter().filter(|&&c| c == digit).count() as u8)
    }
}

impl Game for Sudoku {
    const PKG: &'static [u8] = b"BRAIN GAMES";
    const ID: u8 = 2;
    const TITLE: &'static [u8] = b"SUDOKU";
    const HELP: [&'static [u8]; 2] = [b"ARROWS * # MOVE", b"1-9 WRITE 0 CLEAR"];
    const LEVELS: &'static [&'static [u8]] = &[b"EASY", b"MEDIUM", b"HARD"];

    fn start(&mut self, sh: &mut Shell) {
        let which = sh.level as usize * PER_LEVEL + sh.rng.below(PER_LEVEL as u32) as usize;
        let (rows, cols, digits) = (shuffled(&mut sh.rng), shuffled(&mut sh.rng), shuffled(&mut sh.rng));
        let turn = sh.rng.below(2) == 0;
        for i in 0..81 {
            let (r, c) = (rows[i / 9] as usize, cols[i % 9] as usize);
            let from = if turn { c * 9 + r } else { r * 9 + c };
            let pair = PUZZLES[which][from / 2];
            let digit = if from % 2 == 0 { pair >> 4 } else { pair & 15 };
            self.given[i] = GIVEN[which][from / 8] >> (from % 8) & 1 != 0;
            self.cell[i] = if self.given[i] { digits[digit as usize - 1] + 1 } else { 0 };
        }
        self.cur = 40;
        self.time = 0;
    }

    fn key(&mut self, api: &Api, sh: &mut Shell, id: u8, kind: u8) {
        if !matches!(kind, PRESS | REPEAT) {
            return;
        }
        let i = self.cur as usize;
        match id {
            KEY_UP => self.cur = (self.cur + 72) % 81,
            KEY_DOWN => self.cur = (self.cur + 9) % 81,
            KEY_STAR => self.cur = (self.cur + 80) % 81,
            KEY_POUND => self.cur = (self.cur + 1) % 81,
            0..=9 if kind == PRESS && !self.given[i] => {
                self.cell[i] = id;
                if !self.cell.contains(&0) && !(0..81).any(|i| self.clash(i)) {
                    // Any solved level beats a lower one, and quicker is better.
                    let score = (sh.level as u32 + 1) * 1000 - (self.time / 20_000).min(900);
                    sh.end::<Self>(api, true, b"SOLVED!", Some(score), 1500);
                }
            }
            _ => {}
        }
    }

    fn tick(&mut self, _: &Api, _: &mut Shell, dt: u32) {
        self.time += dt;
    }

    fn draw(&mut self, api: &Api, sh: &Shell, full: bool) {
        let p = pal();
        if full {
            self.drawn = [UNSEEN; 81];
            self.drawn_left = [UNSEEN; 9];
            (api.fill_rect)(LEFT, TOP, SIZE as u16, SIZE as u16, p.line);
            for i in 0..4 {
                let at = i * 3 * CELL;
                (api.fill_rect)(LEFT + at, TOP, 1, SIZE as u16, p.text);
                (api.fill_rect)(LEFT, TOP + at, SIZE as u16, 1, p.text);
            }
        }
        let secs = self.time / 10_000;
        if full || secs != self.drawn_secs {
            self.drawn_secs = secs;
            shell::clock(api, secs);
        }
        // Nothing to peek at before the clock runs, or while it's stopped.
        let hidden = matches!(sh.phase, Phase::Ready | Phase::Paused);
        let same = self.cell[self.cur as usize];
        for i in 0..81 {
            let d = if hidden { 0 } else { self.cell[i] };
            let cursor = i == self.cur as usize && sh.phase == Phase::Playing;
            let look = d
                | u8::from(cursor) << 4
                | u8::from(d != 0 && d == same) << 5
                | u8::from(!hidden && self.clash(i)) << 6
                | u8::from(self.given[i]) << 7;
            if look == self.drawn[i] {
                continue;
            }
            self.drawn[i] = look;
            let (x, y) = (LEFT + 1 + (i % 9) as i16 * CELL, TOP + 1 + (i / 9) as i16 * CELL);
            let size = CELL as u16 - 1;
            let bg = if cursor {
                p.accent
            } else if look & 0x20 != 0 {
                p.card_hi
            } else {
                p.bg
            };
            (api.fill_rect)(x, y, size, size, bg);
            if d != 0 {
                let ink = if cursor {
                    p.bg
                } else if look & 0x40 != 0 {
                    p.alert
                } else if self.given[i] {
                    p.text
                } else {
                    p.ok
                };
                text(api, x + (CELL - 6) / 2, y + (CELL - 11) / 2, &[b'0' + d], ink, bg, F6);
            }
        }
        // How many of each digit are still to place.
        for d in 0..9 {
            let left = if hidden { 0 } else { self.left(d as u8 + 1) };
            if left == self.drawn_left[d] {
                continue;
            }
            self.drawn_left[d] = left;
            let ink = if left == 0 { p.line } else { p.text };
            let digit = [b'1' + d as u8];
            if TALL {
                let x = LEFT + 4 + d as i16 * CELL;
                text(api, x, H - 22, &digit, ink, p.bg, F6);
                text(api, x, H - 10, &[b'0' + left], if left == 0 { p.bg } else { p.dim }, p.bg, F5);
            } else {
                let y = TOP + d as i16 * CELL;
                text(api, 128, y + 1, &digit, ink, p.bg, F6);
                text(api, 142, y + 2, &[b'0' + left], if left == 0 { p.bg } else { p.dim }, p.bg, F5);
            }
        }
    }
}
