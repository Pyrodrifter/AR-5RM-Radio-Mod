//! CHECKERS against the radio, by the usual American rules: jumps are compulsory, a jump
//! goes on while it can, and a piece that reaches the far side becomes a king.
//! 2 4 6 8 move, 5 picks a piece and then its square.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../../shell.rs"]
mod shell;
use shell::{Game, Phase, Shell, TALL};

const CELL: i16 = if TALL { 16 } else { 14 };
const LEFT: i16 = (W - 8 * CELL) / 2;
const TOP: i16 = if TALL { 23 } else { BAR + 1 };
const DEPTH: [u8; 3] = [2, 4, 8];
/// About a second of thinking on the radio.
pub const MOST_NODES: u32 = 20_000;
const NONE: u8 = 32;
const UNSEEN: u8 = 0xFF;
/// Moves by each side with no jump and no man moved before it's a draw.
const DULL_LIMIT: u8 = 80;

/// Squares are numbered 0-31, four to a row from the top, dark ones only.
#[derive(Clone, Copy)]
pub struct Pos {
    /// The player's pieces, who moves up, then the radio's.
    pub side: [u32; 2],
    pub kings: u32,
    pub turn: u8,
    /// The piece that has to go on jumping, or NONE.
    pub chain: u8,
}

#[derive(Clone, Copy)]
pub struct Move {
    pub from: u8,
    pub to: u8,
    /// The piece jumped over, or NONE.
    over: u8,
}

struct Checkers {
    pos: Pos,
    cur: u8,
    picked: u8,
    wait: u32,
    last: u32,
    dull: u8,
    drawn: [u8; 32],
    drawn_turn: u8,
}

static mut SHELL: Shell = Shell::new();
static mut GAME: Checkers = Checkers {
    pos: Pos { side: [0; 2], kings: 0, turn: 0, chain: NONE },
    cur: 0,
    picked: NONE,
    wait: 0,
    last: 0,
    dull: 0,
    drawn: [UNSEEN; 32],
    drawn_turn: 9,
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    unsafe { shell::run(&mut *core::ptr::addr_of_mut!(GAME), &mut *core::ptr::addr_of_mut!(SHELL), api, ev) }
}

/// The position and whose turn it is, for the PC simulator's tests.
#[cfg(not(target_os = "none"))]
pub fn position() -> (Pos, u8) {
    let g = unsafe { &*core::ptr::addr_of!(GAME) };
    (g.pos, g.cur)
}

/// The next square in a direction (bit 0 right, bit 1 down), or NONE.
fn next(sq: u8, dir: u8) -> u8 {
    if sq == NONE {
        return NONE;
    }
    let y = (sq / 4) as i8 + if dir & 2 != 0 { 1 } else { -1 };
    let x = xy(sq).0 as i8 + if dir & 1 != 0 { 1 } else { -1 };
    if (0..8).contains(&x) && (0..8).contains(&y) {
        (y * 4 + x / 2) as u8
    } else {
        NONE
    }
}

fn xy(sq: u8) -> (u8, u8) {
    let y = sq / 4;
    (sq % 4 * 2 + (y + 1) % 2, y)
}

fn has(set: u32, sq: u8) -> bool {
    sq < 32 && set >> sq & 1 != 0
}

impl Pos {
    /// What a piece can do in one direction: jump, or step if `jumps` is false.
    fn one(&self, from: u8, dir: u8, jumps: bool) -> Option<Move> {
        let me = self.turn as usize;
        // Men only go forward: up for the player, down for the radio.
        if !has(self.side[me], from) || (dir >> 1 != self.turn && !has(self.kings, from)) {
            return None;
        }
        let near = next(from, dir);
        if jumps && !has(self.side[me ^ 1], near) {
            return None;
        }
        let taken = self.side[0] | self.side[1];
        let (to, over) = if jumps { (next(near, dir), near) } else { (near, NONE) };
        if to == NONE || has(taken, to) {
            return None;
        }
        Some(Move { from, to, over })
    }

    /// The `i`-th of 128 possible moves, if the rules allow it.
    pub fn nth(&self, i: u8, jumps: bool) -> Option<Move> {
        if self.chain != NONE && self.chain != i / 4 {
            return None;
        }
        self.one(i / 4, i % 4, jumps)
    }

    /// The pieces whose turn it is.
    fn movers(&self) -> u32 {
        if self.chain != NONE { 1 << self.chain } else { self.side[self.turn as usize] }
    }

    pub fn must_jump(&self) -> bool {
        let mut left = self.movers();
        while left != 0 {
            let from = left.trailing_zeros() as u8;
            left &= left - 1;
            if (0..4).any(|d| self.one(from, d, true).is_some()) {
                return true;
            }
        }
        false
    }

    pub fn make(&self, m: Move) -> Pos {
        let mut p = *self;
        let me = self.turn as usize;
        let (from, to) = (1u32 << m.from, 1u32 << m.to);
        p.side[me] ^= from | to;
        let was_king = self.kings & from != 0;
        p.kings &= !from;
        let crowned = !was_king && m.to / 4 == if me == 0 { 0 } else { 7 };
        if was_king || crowned {
            p.kings |= to;
        }
        p.chain = NONE;
        if m.over != NONE {
            let over = !(1u32 << m.over);
            p.side[me ^ 1] &= over;
            p.kings &= over;
            // Becoming a king ends the move.
            if !crowned && (0..4).any(|d| p.one(m.to, d, true).is_some()) {
                p.chain = m.to;
                return p;
            }
        }
        p.turn ^= 1;
        p
    }

    fn judge(&self) -> i16 {
        let of = |s: usize| {
            let (men, kings) = (self.side[s] & !self.kings, self.side[s] & self.kings);
            // Men are worth more as they advance, and a full back row keeps kings out.
            let (far, home) = if s == 0 { (0x0000_FFF0u32, 0xF000_0000u32) } else { (0x0FFF_0000, 0x0000_000F) };
            let c = |b: u32| b.count_ones() as i16;
            100 * c(men) + 160 * c(kings) + 6 * c(men & far) + 8 * c(men & home) + 5 * c(kings & 0x0066_6600)
        };
        let me = self.turn as usize;
        of(me) - of(me ^ 1)
    }
}

/// Positions looked at for the current move, which is what takes the time.
pub static mut NODES: u32 = 0;

/// How good the position is for the side to move. Worth nothing once NODES runs out.
pub fn search(p: &Pos, depth: u8, mut low: i16, high: i16) -> i16 {
    let spent = unsafe {
        NODES += 1;
        NODES >= MOST_NODES
    };
    if spent {
        return 0;
    }
    let jumps = p.must_jump();
    // Never stops to judge in the middle of an exchange.
    if depth == 0 && !jumps {
        return p.judge();
    }
    let mut best = -15_000 - depth as i16;
    let mut left = p.movers();
    while left != 0 {
        let from = left.trailing_zeros() as u8;
        left &= left - 1;
        for dir in 0..4 {
            let Some(m) = p.one(from, dir, jumps) else { continue };
            let q = p.make(m);
            let v = if q.turn == p.turn {
                search(&q, depth, low, high)
            } else {
                -search(&q, depth.saturating_sub(1), -high, -low)
            };
            best = best.max(v);
            low = low.max(v);
            if low >= high {
                return best;
            }
        }
    }
    best
}

impl Checkers {
    fn choose(&self, sh: &mut Shell) -> Option<Move> {
        let p = &self.pos;
        let jumps = p.must_jump();
        let mut best = None;
        unsafe { NODES = 0 };
        // Looks one move further each time, and keeps the last look it could finish.
        for depth in 1..=DEPTH[sh.level as usize] {
            let mut found = None;
            let mut top = -16_000;
            for i in 0..128 {
                let Some(m) = p.nth(i, jumps) else { continue };
                let q = p.make(m);
                // Anything worse than the best so far needn't be worked out.
                let low = top - 6;
                let v = if q.turn == p.turn {
                    search(&q, depth, low, 16_000)
                } else {
                    -search(&q, depth - 1, -16_000, -low)
                } + sh.rng.below(6) as i16;
                if v > top || found.is_none() {
                    top = v;
                    found = Some(m);
                }
            }
            if unsafe { NODES } >= MOST_NODES && best.is_some() {
                break;
            }
            best = found;
        }
        best
    }

    fn play(&mut self, api: &Api, sh: &mut Shell, m: Move) {
        let man = !has(self.pos.kings, m.from);
        self.dull = if man || m.over != NONE { 0 } else { self.dull + 1 };
        self.pos = self.pos.make(m);
        self.last = 1 << m.from | 1 << m.to;
        self.picked = if self.pos.turn == 0 { self.pos.chain } else { NONE };
        self.wait = 5_000;
        if !(0..128).any(|i| self.pos.nth(i, true).or(self.pos.nth(i, false)).is_some()) {
            if self.pos.turn == 1 {
                let left = self.pos.side[0].count_ones();
                sh.end::<Self>(api, true, b"YOU WIN!", Some((sh.level as u32 + 1) * 100 + left), 1500);
            } else {
                sh.end::<Self>(api, false, b"RADIO WINS", None, 1500);
            }
        } else if self.dull >= DULL_LIMIT {
            sh.end::<Self>(api, false, b"A DRAW", None, 1500);
        }
    }

    /// Where the picked piece can go, or every piece that can move.
    fn hints(&self) -> u32 {
        if self.pos.turn != 0 {
            return 0;
        }
        let jumps = self.pos.must_jump();
        let mut out = 0;
        for i in 0..128 {
            if let Some(m) = self.pos.nth(i, jumps) {
                if self.picked == NONE {
                    out |= 1 << m.from;
                } else if self.picked == m.from {
                    out |= 1 << m.to;
                }
            }
        }
        out
    }
}

impl Game for Checkers {
    const PKG: &'static [u8] = b"BOARD GAMES";
    const ID: u8 = 3;
    const TITLE: &'static [u8] = b"CHECKERS";
    const HELP: [&'static [u8]; 2] = [b"2 4 6 8 MOVE", b"5 PICK, PLACE"];
    const LEVELS: &'static [&'static [u8]] = &[b"EASY", b"NORMAL", b"HARD"];

    fn start(&mut self, _: &mut Shell) {
        self.pos = Pos { side: [0xFFF0_0000, 0x0000_0FFF], kings: 0, turn: 0, chain: NONE };
        self.cur = 21;
        self.picked = NONE;
        self.last = 0;
        self.dull = 0;
    }

    fn key(&mut self, api: &Api, sh: &mut Shell, id: u8, kind: u8) {
        if !matches!(kind, PRESS | REPEAT) {
            return;
        }
        // Only the dark squares: up and down slide half a step sideways.
        let (row, col) = (self.cur / 4, self.cur % 4);
        if let Some(dir) = Dir::of_key(id) {
            self.cur = match dir {
                Dir::Up => (row + 7) % 8 * 4 + col,
                Dir::Down => (row + 1) % 8 * 4 + col,
                Dir::Left => row * 4 + (col + 3) % 4,
                Dir::Right => row * 4 + (col + 1) % 4,
            };
            return;
        }
        if id != 5 || kind != PRESS || self.pos.turn != 0 {
            return;
        }
        let jumps = self.pos.must_jump();
        for i in 0..128 {
            match self.pos.nth(i, jumps) {
                Some(m) if m.from == self.picked && m.to == self.cur => {
                    self.play(api, sh, m);
                    return;
                }
                _ => {}
            }
        }
        if self.pos.chain == NONE {
            let can = (0..4).any(|d| self.pos.one(self.cur, d, jumps).is_some());
            self.picked = if can && self.picked != self.cur { self.cur } else { NONE };
        }
    }

    fn tick(&mut self, api: &Api, sh: &mut Shell, dt: u32) {
        self.wait = self.wait.saturating_sub(dt);
        if self.wait == 0 && self.pos.turn == 1 && sh.phase == Phase::Playing {
            if let Some(m) = self.choose(sh) {
                self.play(api, sh, m);
            }
        }
    }

    fn draw(&mut self, api: &Api, sh: &Shell, full: bool) {
        let p = pal();
        if full {
            self.drawn = [UNSEEN; 32];
            self.drawn_turn = 9;
            (api.fill_rect)(LEFT, TOP, 8 * CELL as u16, 8 * CELL as u16, p.card_hi);
        }
        let hints = self.hints();
        for sq in 0..32u8 {
            let who = if has(self.pos.side[0], sq) { 1 } else if has(self.pos.side[1], sq) { 2 } else { 0 };
            let cursor = sq == self.cur && sh.phase == Phase::Playing;
            let look = who
                | u8::from(has(self.pos.kings, sq)) << 2
                | u8::from(cursor) << 3
                | u8::from(sq == self.picked) << 4
                | u8::from(has(hints, sq)) << 5
                | u8::from(has(self.last, sq)) << 6;
            if look == self.drawn[sq as usize] {
                continue;
            }
            self.drawn[sq as usize] = look;
            let (x, y) = xy(sq);
            let (x, y) = (LEFT + x as i16 * CELL, TOP + y as i16 * CELL);
            let size = CELL as u16;
            let edge = if cursor {
                p.text
            } else if sq == self.picked {
                p.ok
            } else if has(self.last, sq) {
                p.dim
            } else {
                p.bg
            };
            (api.fill_rect)(x, y, size, size, edge);
            (api.fill_rect)(x + 1, y + 1, size - 2, size - 2, p.bg);
            let (cx, cy) = (x + CELL / 2, y + CELL / 2);
            if who != 0 {
                (api.draw_circle)(cx, cy, size / 2 - 3, if who == 1 { p.accent } else { p.text }, true);
                if has(self.pos.kings, sq) {
                    (api.draw_circle)(cx, cy, size / 2 - 5, p.bg, false);
                }
                if has(hints, sq) {
                    (api.fill_rect)(cx - 1, cy - 1, 2, 2, p.bg);
                }
            } else if has(hints, sq) {
                (api.fill_rect)(cx - 1, cy - 1, 3, 3, p.ok);
            }
        }
        if self.pos.turn != self.drawn_turn {
            self.drawn_turn = self.pos.turn;
            (api.fill_rect)(W - 60, 0, 60, BAR as u16, p.card);
            let (who, color): (&[u8], u16) = if self.pos.turn == 0 { (b"YOU", p.accent) } else { (b"RADIO", p.text) };
            text_right(api, W - 4, 2, who, color, p.card, F6);
        }
    }
}
