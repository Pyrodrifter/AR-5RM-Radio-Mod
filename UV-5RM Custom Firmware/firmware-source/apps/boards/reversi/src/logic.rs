//! REVERSI against the radio: trap its discs between yours to turn them over. 2 4 6 8 move,
//! 5 plays. Dots show where you can go.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../../shell.rs"]
mod shell;
use shell::{steer, Game, Phase, Shell, TALL};

const CELL: i16 = 14;
const LEFT: i16 = if TALL { 8 } else { 2 };
const TOP: i16 = BAR + 1;
const DEPTH: [u8; 3] = [1, 3, 5];
const UNSEEN: u8 = 0xFF;

const A_FILE: u64 = 0x0101_0101_0101_0101;
const H_FILE: u64 = A_FILE << 7;
const CORNERS: u64 = 0x8100_0000_0000_0081;
/// Next to a corner on the slant, and along the edge: these give corners away.
const BY_CORNER: u64 = 0x0042_0000_0000_4200;
const EDGE_BY_CORNER: u64 = 0x4281_0000_0000_8142;
const EDGES: u64 = 0x3C00_8181_8181_003C;

struct Reversi {
    /// The player's discs, then the radio's.
    side: [u64; 2],
    turn: usize,
    cur: (u8, u8),
    wait: u32,
    last: u64,
    passed: bool,
    drawn: [u8; 64],
    panel: bool,
}

static mut SHELL: Shell = Shell::new();
static mut GAME: Reversi = Reversi {
    side: [0; 2],
    turn: 0,
    cur: (0, 0),
    wait: 0,
    last: 0,
    passed: false,
    drawn: [UNSEEN; 64],
    panel: true,
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    unsafe { shell::run(&mut *core::ptr::addr_of_mut!(GAME), &mut *core::ptr::addr_of_mut!(SHELL), api, ev) }
}

/// The position and whose turn it is, for the PC simulator's tests.
#[cfg(not(target_os = "none"))]
pub fn position() -> ([u64; 2], bool) {
    let g = unsafe { &*core::ptr::addr_of!(GAME) };
    (g.side, g.turn == 0)
}

/// Moves every disc one square in one of the eight directions, dropping any that leave.
fn shift(b: u64, dir: u8) -> u64 {
    match dir {
        0 => b << 8,
        1 => b >> 8,
        2 => (b & !H_FILE) << 1,
        3 => (b & !A_FILE) >> 1,
        4 => (b & !H_FILE) << 9,
        5 => (b & !A_FILE) >> 9,
        6 => (b & !A_FILE) << 7,
        _ => (b & !H_FILE) >> 7,
    }
}

/// Every square `me` can play.
pub fn moves(me: u64, them: u64) -> u64 {
    let empty = !(me | them);
    let mut out = 0;
    for dir in 0..8 {
        let mut run = shift(me, dir) & them;
        for _ in 0..5 {
            run |= shift(run, dir) & them;
        }
        out |= shift(run, dir) & empty;
    }
    out
}

/// The discs a move turns over.
pub fn flips(me: u64, them: u64, at: u64) -> u64 {
    let mut out = 0;
    for dir in 0..8 {
        let mut run = 0;
        let mut b = shift(at, dir);
        while b & them != 0 {
            run |= b;
            b = shift(b, dir);
        }
        if b & me != 0 {
            out |= run;
        }
    }
    out
}

fn n(b: u64) -> i16 {
    b.count_ones() as i16
}

fn judge(me: u64, them: u64) -> i16 {
    let of = |s: u64| 30 * n(s & CORNERS) - 12 * n(s & BY_CORNER) - 5 * n(s & EDGE_BY_CORNER) + 3 * n(s & EDGES);
    of(me) - of(them) + 2 * (n(moves(me, them)) - n(moves(them, me)))
}

/// Positions looked at for the current move, which is what takes the time.
pub static mut NODES: u32 = 0;

pub fn search(me: u64, them: u64, depth: u8, mut low: i16, high: i16, passed: bool) -> i16 {
    unsafe { NODES += 1 };
    let mut left = moves(me, them);
    if left == 0 {
        if passed {
            return 100 * (n(me) - n(them));
        }
        return -search(them, me, depth, -high, -low, true);
    }
    if depth == 0 {
        return judge(me, them);
    }
    let mut best = -20_000;
    while left != 0 {
        // Corners first: they're usually best, which cuts the search short.
        let pick = if left & CORNERS != 0 { left & CORNERS } else { left };
        let at = pick & pick.wrapping_neg();
        left &= !at;
        let turned = flips(me, them, at);
        let v = -search(them & !turned, me | turned | at, depth - 1, -high, -low, false);
        best = best.max(v);
        low = low.max(v);
        if low >= high {
            break;
        }
    }
    best
}

impl Reversi {
    fn play(&mut self, api: &Api, sh: &mut Shell, at: u64) {
        let (me, them) = (self.turn, self.turn ^ 1);
        let turned = flips(self.side[me], self.side[them], at);
        self.side[me] |= turned | at;
        self.side[them] &= !turned;
        self.last = at;
        self.panel = true;
        self.wait = 6_000;
        self.passed = false;
        self.turn = them;
        if moves(self.side[them], self.side[me]) == 0 {
            self.turn = me;
            self.passed = true;
            if moves(self.side[me], self.side[them]) == 0 {
                self.finish(api, sh);
            }
        }
    }

    fn finish(&mut self, api: &Api, sh: &mut Shell) {
        self.passed = false;
        let margin = n(self.side[0]) - n(self.side[1]);
        if margin > 0 {
            sh.end::<Self>(api, true, b"YOU WIN!", Some((sh.level as u32 + 1) * 100 + margin as u32), 2_500);
        } else {
            sh.end::<Self>(api, false, if margin == 0 { b"A DRAW" } else { b"RADIO WINS" }, None, 2_500);
        }
    }

    fn choose(&self, sh: &mut Shell) -> u64 {
        unsafe { NODES = 0 };
        let [them, me] = self.side;
        let mut left = moves(me, them);
        let mut best = (i16::MIN, 0);
        while left != 0 {
            let at = left & left.wrapping_neg();
            left &= !at;
            let turned = flips(me, them, at);
            // Anything worse than the best so far needn't be worked out.
            let low = best.0.max(-20_000) - 3;
            let v = -search(them & !turned, me | turned | at, DEPTH[sh.level as usize] - 1, -20_010, -low, false)
                + sh.rng.below(3) as i16;
            if v > best.0 {
                best = (v, at);
            }
        }
        best.1
    }

    fn count(&self, api: &Api, x: i16, y: i16, who: usize) {
        let p = pal();
        let (name, color): (&[u8], u16) = if who == 0 { (b"YOU", p.accent) } else { (b"RADIO", p.text) };
        (api.draw_circle)(x + 4, y + 4, 4, color, true);
        text(api, x + 12, y, name, if self.turn == who { p.text } else { p.dim }, p.bg, F5);
        let v = Num::new(api, n(self.side[who]) as u32);
        let y = y + 11;
        (api.fill_rect)(x, y, 20, 18, p.bg);
        text(api, x, y, v.as_bytes(), p.text, p.bg, F9);
    }
}

impl Game for Reversi {
    const PKG: &'static [u8] = b"BOARD GAMES";
    const ID: u8 = 2;
    const TITLE: &'static [u8] = b"REVERSI";
    const HELP: [&'static [u8]; 2] = [b"2 4 6 8 MOVE", b"5 PLAY"];
    const LEVELS: &'static [&'static [u8]] = &[b"EASY", b"NORMAL", b"HARD"];

    fn start(&mut self, _: &mut Shell) {
        self.side = [1 << 28 | 1 << 35, 1 << 27 | 1 << 36];
        self.turn = 0;
        self.cur = (3, 2);
        self.last = 0;
        self.passed = false;
        self.panel = true;
    }

    fn key(&mut self, api: &Api, sh: &mut Shell, id: u8, kind: u8) {
        if steer(&mut self.cur, id, kind, 8, 8) || self.turn != 0 {
            return;
        }
        let at = 1u64 << (self.cur.1 * 8 + self.cur.0);
        if id == 5 && kind == PRESS && moves(self.side[0], self.side[1]) & at != 0 {
            self.play(api, sh, at);
        }
    }

    fn tick(&mut self, api: &Api, sh: &mut Shell, dt: u32) {
        self.wait = self.wait.saturating_sub(dt);
        if self.wait == 0 && self.turn == 1 && sh.phase == Phase::Playing {
            let at = self.choose(sh);
            self.play(api, sh, at);
        }
    }

    fn draw(&mut self, api: &Api, sh: &Shell, full: bool) {
        let p = pal();
        if full {
            self.drawn = [UNSEEN; 64];
            self.panel = true;
        }
        let can = if self.turn == 0 { moves(self.side[0], self.side[1]) } else { 0 };
        for i in 0..64 {
            let bit = 1u64 << i;
            let (x, y) = (i as u8 % 8, i as u8 / 8);
            let who = if self.side[0] & bit != 0 { 1 } else if self.side[1] & bit != 0 { 2 } else { 0 };
            let at_cursor = (x, y) == self.cur && sh.phase == Phase::Playing;
            let look = who | u8::from(at_cursor) << 2 | u8::from(self.last == bit) << 3 | u8::from(can & bit != 0) << 4;
            if look == self.drawn[i as usize] {
                continue;
            }
            self.drawn[i as usize] = look;
            let (x, y) = (LEFT + x as i16 * CELL, TOP + y as i16 * CELL);
            let size = CELL as u16 - 1;
            (api.fill_rect)(x, y, size, size, if at_cursor { p.text } else { p.card_hi });
            if at_cursor {
                (api.fill_rect)(x + 1, y + 1, size - 2, size - 2, p.card);
            }
            let (cx, cy) = (x + CELL / 2 - 1, y + CELL / 2 - 1);
            if who != 0 {
                (api.draw_circle)(cx, cy, CELL as u16 / 2 - 3, if who == 1 { p.accent } else { p.text }, true);
                if self.last == bit {
                    (api.fill_rect)(cx, cy, 2, 2, p.bg);
                }
            } else if can & bit != 0 {
                (api.fill_rect)(cx, cy, 2, 2, p.ok);
            }
        }
        if self.panel {
            self.panel = false;
            let note: &[u8] = match (self.passed, self.turn) {
                (false, _) => b"",
                (true, 0) => b"IT PASSES",
                (true, _) => b"YOU PASS",
            };
            let (you, radio) = if TALL { ((16, 130), (80, 130)) } else { ((119, 24), (119, 62)) };
            self.count(api, you.0, you.1, 0);
            self.count(api, radio.0, radio.1, 1);
            (api.fill_rect)(W - 64, 0, 64, BAR as u16, p.card);
            text_right(api, W - 4, 2, note, p.warn, p.card, F6);
        }
    }
}
