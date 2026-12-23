//! FOUR IN A ROW against the radio. 1-7 drop into that column, or the arrows
//! choose one and 0 drops.
//!
//! The board is a 49-bit number for each side, seven bits a column with the top one always
//! empty, so lines of four show up as shifts.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../../shell.rs"]
mod shell;
use shell::{Game, Phase, Shell, TALL};

const COLS: usize = 7;
const ROWS: usize = 6;
const CELL: i16 = if TALL { 18 } else { 16 };
const LEFT: i16 = (W - COLS as i16 * CELL) / 2;
const TOP: i16 = if TALL { 34 } else { H - ROWS as i16 * CELL };
const ARROW_Y: i16 = TOP - 12;
const FULL: u64 = {
    let mut m = 0;
    let mut c = 0;
    while c < COLS {
        m |= 0x3F << (c * 7);
        c += 1;
    }
    m
};
const FALL: u32 = 350;
const DEPTH: [u8; 3] = [2, 4, 8];
/// Middle columns first, which finds good moves sooner.
const ORDER: [usize; COLS] = [3, 2, 4, 1, 5, 0, 6];
const UNSEEN: u8 = 0xFF;

struct Four {
    /// The player's discs, then the radio's.
    side: [u64; 2],
    turn: usize,
    col: u8,
    /// A disc on its way down: its column and row, and where it stops.
    falling: Option<(u8, u8, u8)>,
    wait: u32,
    line: u64,
    last: u64,
    drawn: [u8; COLS * ROWS],
    drawn_col: u8,
    drawn_turn: usize,
}

static mut SHELL: Shell = Shell::new();
static mut GAME: Four = Four {
    side: [0; 2],
    turn: 0,
    col: 3,
    falling: None,
    wait: 0,
    line: 0,
    last: 0,
    drawn: [UNSEEN; COLS * ROWS],
    drawn_col: UNSEEN,
    drawn_turn: 9,
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    unsafe { shell::run(&mut *core::ptr::addr_of_mut!(GAME), &mut *core::ptr::addr_of_mut!(SHELL), api, ev) }
}

/// The position and whose turn it is, for the PC simulator's tests.
#[cfg(not(target_os = "none"))]
pub fn position() -> ([u64; 2], bool) {
    let g = unsafe { &*core::ptr::addr_of!(GAME) };
    (g.side, g.turn == 0 && g.falling.is_none())
}

/// Every disc that is part of a line of four.
pub fn lines(p: u64) -> u64 {
    let mut out = 0;
    for d in [1, 7, 6, 8] {
        let m = p & p >> d & p >> (2 * d) & p >> (3 * d);
        out |= m | m << d | m << (2 * d) | m << (3 * d);
    }
    out
}

/// Empty squares that would finish a line of four.
pub fn threats(p: u64, taken: u64) -> u64 {
    let mut r = p << 1 & p << 2 & p << 3;
    for d in [7, 6, 8] {
        let q = p << d & p << (2 * d);
        r |= q & p << (3 * d) | q & p >> d;
        let q = p >> d & p >> (2 * d);
        r |= q & p << d | q & p >> (3 * d);
    }
    r & FULL & !taken
}

/// The square a disc in this column lands on, or 0 if the column is full.
pub fn landing(taken: u64, col: usize) -> u64 {
    let column = 0x3F << (col * 7);
    (taken + (1 << (col * 7))) & column & !taken
}

/// Positions looked at for the current move, which is what takes the time.
pub static mut NODES: u32 = 0;

/// How good the position is for the side to move.
pub fn search(me: u64, them: u64, depth: u8, mut low: i16, high: i16) -> i16 {
    unsafe { NODES += 1 };
    let taken = me | them;
    if taken == FULL {
        return 0;
    }
    let mine = threats(me, taken);
    let open = |c: usize| landing(taken, c);
    if (0..COLS).any(|c| mine & open(c) != 0) {
        return 1000 + depth as i16;
    }
    if depth == 0 {
        let center = 0x3F << 21;
        return 8 * (mine.count_ones() as i16 - threats(them, taken).count_ones() as i16)
            + 2 * ((me & center).count_ones() as i16 - (them & center).count_ones() as i16);
    }
    let mut best = i16::MIN + 1;
    for c in ORDER {
        let to = open(c);
        if to != 0 {
            let v = -search(them, me | to, depth - 1, -high, -low);
            best = best.max(v);
            low = low.max(v);
            if low >= high {
                break;
            }
        }
    }
    best
}

impl Four {
    fn choose(&self, sh: &mut Shell) -> u8 {
        unsafe { NODES = 0 };
        let [them, me] = self.side;
        let taken = me | them;
        let depth = DEPTH[sh.level as usize];
        let mut best = (i16::MIN, 0);
        for c in ORDER {
            let to = landing(taken, c);
            if to == 0 {
                continue;
            }
            // Anything worse than the best so far needn't be worked out.
            let low = (best.0.max(-20_000) - 8) / 4 - 1;
            // A little chance between moves that are about as good keeps games different.
            let v = if threats(me, taken) & to != 0 {
                9000
            } else {
                4 * -search(them, me | to, depth - 1, -5000, -low) + sh.rng.below(8) as i16
            };
            if v > best.0 {
                best = (v, c as u8);
            }
        }
        best.1
    }

    fn drop(&mut self, col: u8) {
        let to = landing(self.side[0] | self.side[1], col as usize);
        if to != 0 && self.falling.is_none() {
            let row = to.trailing_zeros() as u8 - col * 7;
            self.falling = Some((col, ROWS as u8 - 1, row));
            self.wait = FALL;
        }
    }

    fn land(&mut self, api: &Api, sh: &mut Shell, col: u8, row: u8) {
        self.falling = None;
        self.last = 1 << (col * 7 + row);
        self.side[self.turn] |= self.last;
        self.line = lines(self.side[self.turn]);
        let empty = (FULL & !(self.side[0] | self.side[1])).count_ones();
        if self.line != 0 {
            if self.turn == 0 {
                sh.end::<Self>(api, true, b"YOU WIN!", Some((sh.level as u32 + 1) * 100 + empty), 1800);
            } else {
                sh.end::<Self>(api, false, b"RADIO WINS", None, 1800);
            }
        } else if empty == 0 {
            sh.end::<Self>(api, false, b"A DRAW", None, 1500);
        }
        self.turn ^= 1;
        self.wait = 2_000;
    }
}

impl Game for Four {
    const PKG: &'static [u8] = b"BOARD GAMES";
    const ID: u8 = 1;
    const TITLE: &'static [u8] = b"4 IN A ROW";
    const HELP: [&'static [u8]; 2] = [b"1-7 DROP", b"OR ARROWS AND 0"];
    const LEVELS: &'static [&'static [u8]] = &[b"EASY", b"NORMAL", b"HARD"];

    fn start(&mut self, sh: &mut Shell) {
        self.side = [0; 2];
        self.turn = sh.rng.below(2) as usize;
        self.col = 3;
        self.falling = None;
        self.line = 0;
        self.last = 0;
        self.wait = 4_000;
    }

    fn key(&mut self, _: &Api, _: &mut Shell, id: u8, kind: u8) {
        if self.turn != 0 || self.falling.is_some() {
            return;
        }
        match (id, kind) {
            // The arrows move, and 1-7 drop straight into their column.
            (KEY_UP | KEY_STAR, PRESS | REPEAT) => self.col = (self.col + COLS as u8 - 1) % COLS as u8,
            (KEY_DOWN | KEY_POUND, PRESS | REPEAT) => self.col = (self.col + 1) % COLS as u8,
            (0, PRESS) => self.drop(self.col),
            (1..=7, PRESS) => {
                self.col = id - 1;
                self.drop(self.col);
            }
            _ => {}
        }
    }

    fn tick(&mut self, api: &Api, sh: &mut Shell, dt: u32) {
        self.wait = self.wait.saturating_sub(dt);
        if self.wait > 0 {
            return;
        }
        match self.falling {
            Some((c, r, to)) if r == to => self.land(api, sh, c, r),
            Some((c, r, to)) => {
                self.falling = Some((c, r - 1, to));
                self.wait = FALL;
            }
            None if self.turn == 1 && sh.phase == Phase::Playing => {
                let c = self.choose(sh);
                self.drop(c);
            }
            None => {}
        }
    }

    fn draw(&mut self, api: &Api, _: &Shell, full: bool) {
        let p = pal();
        if full {
            self.drawn = [UNSEEN; COLS * ROWS];
            self.drawn_col = UNSEEN;
            self.drawn_turn = 9;
        }
        for i in 0..COLS * ROWS {
            let (c, r) = (i / ROWS, i % ROWS);
            let bit = 1u64 << (c * 7 + r);
            let falls = matches!(self.falling, Some((fc, fr, _)) if fc as usize == c && fr as usize == r);
            let who = if falls {
                1 + self.turn as u8
            } else if self.side[0] & bit != 0 {
                1
            } else if self.side[1] & bit != 0 {
                2
            } else {
                0
            };
            let look = who | if self.line & bit != 0 { 4 } else if self.last & bit != 0 { 8 } else { 0 };
            if look == self.drawn[i] {
                continue;
            }
            self.drawn[i] = look;
            let x = LEFT + c as i16 * CELL;
            let y = TOP + (ROWS - 1 - r) as i16 * CELL;
            (api.fill_rect)(x, y, CELL as u16, CELL as u16, p.card_hi);
            let color = [p.bg, p.accent, p.text][who as usize];
            let (cx, cy) = (x + CELL / 2, y + CELL / 2);
            (api.draw_circle)(cx, cy, CELL as u16 / 2 - 2, color, true);
            if look & 4 != 0 {
                (api.draw_circle)(cx, cy, 3, p.bg, true);
            } else if look & 8 != 0 {
                (api.fill_rect)(cx - 1, cy - 1, 2, 2, p.bg);
            }
        }
        if self.col != self.drawn_col || self.turn != self.drawn_turn {
            (api.fill_rect)(LEFT, ARROW_Y, (COLS as i16 * CELL) as u16, 10, p.bg);
            if self.turn == 0 {
                let x = LEFT + self.col as i16 * CELL + CELL / 2;
                for i in 0..5 {
                    (api.fill_rect)(x - 4 + i, ARROW_Y + 2 + i, 9 - 2 * i as u16, 1, p.accent);
                }
            }
            (api.fill_rect)(W - 64, 0, 64, BAR as u16, p.card);
            let (who, color): (&[u8], u16) = if self.turn == 0 { (b"YOU", p.accent) } else { (b"RADIO", p.text) };
            text_right(api, W - 4, 2, who, color, p.card, F6);
            self.drawn_col = self.col;
            self.drawn_turn = self.turn;
        }
    }
}
