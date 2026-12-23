//! CHESS: all the rules, against the radio. You play white. A pawn that arrives becomes a queen.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use core::mem::MaybeUninit;
use game_kit::*;

#[path = "../../folder/clip.rs"]
mod clip;

const CELL: i16 = 14;
const TOP: i16 = 15;
/// No square: for a pawn that can't be taken in passing, and for nothing picked up.
const NONE: u8 = 0x88;
const MATE: i32 = 30_000;
/// Positions the radio looks at for one of its moves, at most.
const NODES: u32 = 3_000;

const PAWN: i8 = 1;
const KNIGHT: i8 = 2;
const BISHOP: i8 = 3;
const ROOK: i8 = 4;
const QUEEN: i8 = 5;
const KING: i8 = 6;

type Move = (u8, u8);

/// Squares are 16 * rank + file, so a step off the board always sets a bit of 0x88.
#[derive(Clone, Copy)]
pub struct Pos {
    /// 1 to 6 for white, -1 to -6 for black.
    pub b: [i8; 128],
    pub side: i8,
    /// Who may still castle: white short, long, black short, long.
    pub castle: u8,
    pub ep: u8,
    /// Half moves since a pawn moved or something was taken.
    pub quiet: u8,
}

impl Pos {
    fn at(&self, i: u8) -> i8 {
        self.b[(i & 127) as usize]
    }

    fn put(&mut self, i: u8, piece: i8) {
        self.b[(i & 127) as usize] = piece;
    }
}

#[derive(Clone, Copy)]
struct Undo {
    taken: i8,
    castle: u8,
    ep: u8,
    quiet: u8,
}

/// Every list of moves on the way down the tree, one after another.
pub struct Lists {
    at: [MaybeUninit<Move>; 400],
    n: usize,
    nodes: u32,
}

const EMPTY: Pos = Pos { b: [0; 128], side: 1, castle: 15, ep: NONE, quiet: 0 };

fn setup(p: &mut Pos) {
    for i in 0..0x78 {
        p.put(i, 0);
    }
    (p.side, p.castle, p.ep, p.quiet) = (1, 15, NONE, 0);
    for (i, piece) in [ROOK, KNIGHT, BISHOP, QUEEN, KING, BISHOP, KNIGHT, ROOK].into_iter().enumerate() {
        p.b[i] = piece;
        p.b[16 + i] = PAWN;
        p.b[96 + i] = -PAWN;
        p.b[112 + i] = -piece;
    }
}

/// Piece by piece. A plain copy would bring a large copy routine along.
#[inline(never)]
fn copy(from: &Pos, to: &mut Pos) {
    for i in 0..0x78 {
        to.put(i, unsafe { core::ptr::read_volatile(&from.b[(i & 127) as usize]) });
    }
    (to.side, to.castle, to.ep, to.quiet) = (from.side, from.castle, from.ep, from.quiet);
}

static STEPS: [i8; 16] = [1, -1, 16, -16, 15, 17, -15, -17, 14, 18, 31, 33, -14, -18, -31, -33];

/// Which steps a piece takes, and if it goes on.
fn ways(kind: i8) -> (&'static [i8], bool) {
    match kind {
        KNIGHT => (&STEPS[8..], false),
        BISHOP => (&STEPS[4..8], true),
        ROOK => (&STEPS[..4], true),
        QUEEN => (&STEPS[..8], true),
        _ => (&STEPS[..8], false),
    }
}

fn step(from: u8, by: i8) -> u8 {
    from.wrapping_add(by as u8)
}

/// Can `by` take what stands there?
#[inline(never)]
fn hit(p: &Pos, at: u8, by: i8) -> bool {
    for (i, &d) in STEPS.iter().enumerate() {
        let mut to = step(at, d);
        let mut far = false;
        while to & 0x88 == 0 {
            let piece = p.at(to) * by;
            if piece != 0 {
                let straight = i < 4;
                let on = match piece {
                    KNIGHT => i >= 8,
                    BISHOP => (4..8).contains(&i),
                    ROOK => straight,
                    QUEEN => i < 8,
                    KING => i < 8 && !far,
                    // A pawn takes forward, so it stands behind the square.
                    PAWN => (4..8).contains(&i) && !far && (d < 0) == (by > 0),
                    _ => false,
                };
                if on {
                    return true;
                }
                break;
            }
            if i >= 8 {
                break;
            }
            far = true;
            to = step(to, d);
        }
    }
    false
}

#[inline(never)]
fn check(p: &Pos, side: i8) -> bool {
    let mut k = 0;
    while p.at(k) != KING * side {
        k += 1;
        if k > 0x77 {
            return true;
        }
    }
    hit(p, k, -side)
}

impl Lists {
    pub const fn new() -> Lists {
        Lists { at: [const { MaybeUninit::uninit() }; 400], n: 0, nodes: 0 }
    }

    /// Only for those that are in the list.
    fn get(&self, i: usize) -> Move {
        debug_assert!(i < self.n);
        self.at.get(i).map_or((0, 0), |m| unsafe { m.assume_init() })
    }

    #[inline(never)]
    fn add(&mut self, from: u8, to: u8) {
        if let Some(m) = self.at.get_mut(self.n) {
            *m = MaybeUninit::new((from, to));
            self.n += 1;
        }
    }

    /// Adds the moves of the side that's on. Some may leave the king in check.
    #[inline(never)]
    fn fill(&mut self, p: &Pos, only_takes: bool) {
        let side = p.side;
        for from in 0..0x78u8 {
            // Beside the board there's never a piece.
            let piece = p.at(from) * side;
            if piece <= 0 {
                continue;
            }
            if piece == PAWN {
                let on = 16 * side;
                for d in [on - 1, on + 1] {
                    let to = step(from, d);
                    if to & 0x88 == 0 && (p.at(to) * side < 0 || to == p.ep) {
                        self.add(from, to);
                    }
                }
                let to = step(from, on);
                let last = to >> 4 == if side > 0 { 7 } else { 0 };
                if to & 0x88 == 0 && p.at(to) == 0 && (!only_takes || last) {
                    self.add(from, to);
                    let two = step(to, on);
                    if from >> 4 == if side > 0 { 1 } else { 6 } && p.at(two) == 0 && !only_takes {
                        self.add(from, two);
                    }
                }
                continue;
            }
            let (steps, far) = ways(piece);
            for &d in steps {
                let mut to = step(from, d);
                while to & 0x88 == 0 {
                    let there = p.at(to) * side;
                    if there < 0 || there == 0 && !only_takes {
                        self.add(from, to);
                    }
                    if there != 0 || !far {
                        break;
                    }
                    to = step(to, d);
                }
            }
            if piece == KING && !only_takes {
                let mine = if side > 0 { p.castle & 3 } else { p.castle >> 2 };
                let clear = |a: u8, b: u8| (a..=b).all(|i| p.at(i) == 0);
                let safe = |a: u8, b: u8| (a..=b).all(|i| !hit(p, i, -side));
                if mine & 1 != 0 && clear(from + 1, from + 2) && safe(from, from + 2) {
                    self.add(from, from + 2);
                }
                if mine & 2 != 0 && clear(from - 3, from - 1) && safe(from - 2, from) {
                    self.add(from, from - 2);
                }
            }
        }
    }
}

#[inline(never)]
fn make(p: &mut Pos, (from, to): Move) -> Undo {
    let piece = p.at(from) * p.side;
    let mut was = Undo { taken: p.at(to), castle: p.castle, ep: p.ep, quiet: p.quiet };
    p.put(to, p.at(from));
    p.put(from, 0);
    p.quiet = if piece == PAWN || was.taken != 0 { 0 } else { p.quiet.saturating_add(1) };
    p.ep = NONE;
    if piece == PAWN {
        if to == was.ep {
            // The pawn it passes stands beside where it came from.
            let beside = from & 0x70 | to & 7;
            was.taken = p.at(beside);
            p.put(beside, 0);
        } else if from.abs_diff(to) == 32 {
            p.ep = (from + to) / 2;
        } else if matches!(to >> 4, 0 | 7) {
            p.put(to, QUEEN * p.side);
        }
    } else if piece == KING && from.abs_diff(to) == 2 {
        let (rook, beside) = if to > from { (to + 1, to - 1) } else { (to - 2, to + 1) };
        p.put(beside, ROOK * p.side);
        p.put(rook, 0);
    }
    for at in [from, to] {
        p.castle &= !match at { 0 => 2, 4 => 3, 7 => 1, 0x70 => 8, 0x74 => 12, 0x77 => 4, _ => 0 };
    }
    p.side = -p.side;
    was
}

/// `promoted`: what moved was a pawn before.
#[inline(never)]
fn unmake(p: &mut Pos, (from, to): Move, was: Undo, pawn: bool) {
    p.side = -p.side;
    p.put(from, if pawn { PAWN * p.side } else { p.at(to) });
    p.put(to, was.taken);
    if pawn && to == was.ep {
        p.put(to, 0);
        p.put(from & 0x70 | to & 7, was.taken);
    } else if !pawn && p.at(from) == KING * p.side && from.abs_diff(to) == 2 {
        let (rook, beside) = if to > from { (to + 1, to - 1) } else { (to - 2, to + 1) };
        p.put(rook, ROOK * p.side);
        p.put(beside, 0);
    }
    (p.castle, p.ep, p.quiet) = (was.castle, was.ep, was.quiet);
}

/// Makes the move, calls `then` if it's allowed, and takes it back.
#[inline(always)]
fn with<R>(p: &mut Pos, m: Move, then: impl FnOnce(&mut Pos) -> R) -> Option<R> {
    let pawn = p.at(m.0) == PAWN * p.side;
    let was = make(p, m);
    let r = if check(p, -p.side) { None } else { Some(then(p)) };
    unmake(p, m, was, pawn);
    r
}

#[inline(never)]
fn legal(p: &mut Pos, m: Move) -> bool {
    with(p, m, |_| ()).is_some()
}

/// For the tests: how many games of `depth` half moves there are.
#[allow(dead_code)]
pub fn count(p: &mut Pos, lists: &mut Lists, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let first = lists.n;
    lists.fill(p, false);
    let mut sum = 0;
    for i in first..lists.n {
        let m = lists.get(i);
        sum += with(p, m, |p| count(p, lists, depth - 1)).unwrap_or(0);
    }
    lists.n = first;
    sum
}

static WORTH: [i16; 8] = [0, 100, 320, 330, 500, 900, 0, 0];

fn value(piece: i8) -> i16 {
    WORTH[(piece.unsigned_abs() & 7) as usize]
}

/// How good it is for the side that's on.
#[inline(never)]
fn worth(p: &Pos) -> i32 {
    let (mut sum, mut big) = (0i32, 0i32);
    let mut kings = [0i32; 2];
    for i in 0..0x78 {
        let piece = p.at(i);
        if piece == 0 {
            continue;
        }
        let white = piece > 0;
        let kind = piece.unsigned_abs();
        let (file, rank) = ((i & 7) as i32, (i >> 4) as i32);
        let on = if white { rank } else { 7 - rank };
        let middle = file.min(7 - file) + rank.min(7 - rank);
        let place = match kind as i8 {
            PAWN => on * on + if matches!(file, 3 | 4) && on >= 3 { 18 } else { 0 },
            KNIGHT => middle * 8 - 20,
            BISHOP => middle * 5 - if on == 0 { 15 } else { 0 },
            ROOK => if on == 6 { 20 } else { middle },
            QUEEN => middle,
            _ => {
                kings[white as usize] = middle * 10 + on * 4;
                0
            }
        };
        if kind as i8 > PAWN {
            big += value(piece) as i32;
        }
        let v = value(piece) as i32 + place;
        sum += if white { v } else { -v };
    }
    // The king hides while there are many pieces, and helps when they're gone.
    let king = kings[1] - kings[0];
    sum += if big > 2600 { -king } else { king };
    if p.side > 0 { sum } else { -sum }
}

fn search(p: &mut Pos, lists: &mut Lists, depth: i32, mut low: i32, high: i32, ply: i32) -> i32 {
    lists.nodes += 1;
    let mut best = -MATE + ply;
    if depth <= 0 {
        // Goes on only while pieces are taken.
        best = worth(p);
        if best >= high || depth < -4 || lists.nodes > NODES {
            return best;
        }
        low = low.max(best);
    }
    let first = lists.n;
    lists.fill(p, depth <= 0);
    let mut any = depth <= 0;
    let mut sorted = true;
    for i in first..lists.n {
        if sorted {
            // The most valuable thing to take first, with the least valuable piece.
            let (mut top, mut at) = (0, i);
            for k in i..lists.n {
                let (from, to) = lists.get(k);
                let v = value(p.at(to)) * 8 - p.at(from).unsigned_abs() as i16;
                if v > top {
                    (top, at) = (v, k);
                }
            }
            if at != i {
                lists.at.swap(i, at);
            }
            sorted = top > 0;
        }
        let m = lists.get(i);
        let Some(v) = with(p, m, |p| -search(p, lists, depth - 1, -high, -low, ply + 1)) else { continue };
        any = true;
        best = best.max(v);
        low = low.max(v);
        if low >= high {
            break;
        }
    }
    lists.n = first;
    // Nothing left to move, and not in check: a draw.
    if !any && !check(p, p.side) { 0 } else { best }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    /// The panel at the start. True if a game waits behind it.
    Ready(bool),
    You,
    Radio,
    Over,
}

struct State {
    pos: Pos,
    /// Before your last move, to take it back.
    old: Pos,
    phase: Phase,
    level: u8,
    at: u8,
    from: u8,
    last: Move,
    /// The radio's moves: how many there are, the next to try, and the best so far.
    count: usize,
    next: usize,
    best: (i32, Move),
    words: &'static [u8],
    won: bool,
    rng: Rng,
    /// What's drawn on each square.
    seen: [u8; 64],
    full: bool,
    dirty: bool,
}

static mut STATE: State = State {
    pos: EMPTY, old: EMPTY, phase: Phase::Ready(false), level: 0, at: 0, from: NONE, last: (0, 0), count: 0, next: 0,
    best: (0, (0, 0)), words: b"", won: false, rng: Rng::new(), seen: [0; 64], full: true, dirty: true,
};

/// For the tests.
#[allow(dead_code)]
pub fn now() -> (&'static mut Pos, Phase, u8, &'static [u8]) {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    (&mut s.pos, s.phase, s.at, s.words)
}

/// For the tests: the moves that are allowed.
#[allow(dead_code)]
pub fn allowed(p: &mut Pos) -> impl Iterator<Item = Move> {
    let mut lists = Lists::new();
    lists.fill(p, false);
    let mut good = [(0, 0); 250];
    let mut n = 0;
    for i in 0..lists.n {
        if legal(p, lists.get(i)) {
            good[n] = lists.get(i);
            n += 1;
        }
    }
    good.into_iter().take(n)
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            s.level = 1;
            begin(s);
            s.phase = Phase::Ready(false);
            (api.set_backlight_hold)(true);
        }
        AppEvent::Leave => (api.set_backlight_hold)(false),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: kind @ (PRESS | REPEAT) } => {
            s.dirty = true;
            match s.phase {
                Phase::Ready(waits) if kind == PRESS => {
                    s.full = true;
                    match id {
                        5 => {
                            s.rng.seed(api);
                            begin(s);
                        }
                        KEY_MENU if waits => s.phase = Phase::You,
                        KEY_UP | 2 | 6 => s.level = (s.level + 1) % 3,
                        KEY_DOWN | 8 | 4 => s.level = (s.level + 2) % 3,
                        _ => {}
                    }
                }
                Phase::Over if kind == PRESS => {
                    s.full = true;
                    s.phase = Phase::Ready(false);
                }
                Phase::You => you(s, id, kind),
                _ => {}
            }
        }
        AppEvent::Tick { .. } if s.phase == Phase::Radio => radio(s),
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn begin(s: &mut State) {
    setup(&mut s.pos);
    copy(&s.pos, &mut s.old);
    (s.phase, s.at, s.from, s.last, s.full) = (Phase::You, 0x14, NONE, (NONE, NONE), true);
}

fn you(s: &mut State, id: u8, kind: u8) {
    match id {
        5 if kind == PRESS => {
            let m = (s.from, s.at);
            if s.from == s.at {
                s.from = NONE;
            } else if s.pos.b[s.at as usize] > 0 {
                s.from = s.at;
            } else if s.from != NONE && can(s, m) {
                copy(&s.pos, &mut s.old);
                play(s, m);
            }
        }
        KEY_STAR if kind == PRESS => {
            copy(&s.old, &mut s.pos);
            (s.from, s.last) = (NONE, (NONE, NONE));
        }
        KEY_MENU if kind == PRESS => (s.phase, s.full) = (Phase::Ready(true), true),
        _ => {
            if let Some(d) = Dir::of_key(id) {
                let to = step(s.at, d.dx() as i8 - 16 * d.dy() as i8);
                if to & 0x88 == 0 {
                    s.at = to;
                }
            }
        }
    }
}

fn can(s: &mut State, m: Move) -> bool {
    let mut lists = Lists::new();
    lists.fill(&s.pos, false);
    (0..lists.n).any(|i| lists.get(i) == m) && legal(&mut s.pos, m)
}

/// Makes a move for good, and sees if the game goes on.
fn play(s: &mut State, m: Move) {
    make(&mut s.pos, m);
    (s.last, s.from, s.dirty) = (m, NONE, true);
    let radio = s.pos.side < 0;
    let mut lists = Lists::new();
    lists.fill(&s.pos, false);
    let n = lists.n;
    let stuck = !(0..n).any(|i| legal(&mut s.pos, lists.get(i)));
    s.won = false;
    let alone = s.pos.b.iter().all(|b| matches!(b.abs(), 0 | KING));
    s.words = if stuck && check(&s.pos, s.pos.side) {
        s.won = radio;
        if radio { b"CHECKMATE. YOU WIN" } else { b"CHECKMATE" }
    } else if stuck {
        b"STALEMATE: A DRAW"
    } else if alone || s.pos.quiet >= 100 {
        b"A DRAW"
    } else {
        s.phase = if radio { Phase::Radio } else { Phase::You };
        (s.count, s.next, s.best) = (n, 0, (-2 * MATE, (0, 0)));
        return;
    };
    (s.phase, s.full) = (Phase::Over, true);
}

/// Thinks about one of its moves at a time, so that the keys keep working.
fn radio(s: &mut State) {
    if s.next < s.count {
        // The list isn't kept: it always comes out in the same order.
        let mut lists = Lists::new();
        lists.fill(&s.pos, false);
        let m = lists.get(s.next);
        s.next += 1;
        s.dirty = true;
        let (depth, low) = (s.level as i32, s.best.0);
        // A little chance, so that no two games are alike.
        let luck = s.rng.below(if depth == 0 { 60 } else { 9 }) as i32;
        let Some(v) = with(&mut s.pos, m, |p| -search(p, &mut lists, depth, -2 * MATE, -(low - luck), 1)) else { return };
        let v = v + luck;
        if v > s.best.0 {
            s.best = (v, m);
        }
    } else {
        play(s, s.best.1);
    }
}

static LEVELS: [&[u8; 11]; 3] = [b"< LEVEL 1 >", b"< LEVEL 2 >", b"< LEVEL 3 >"];

static PIECES: [[u16; 12]; 6] = [
    [0, 0, 0b0000_0110_0000_0000, 0b0000_1111_0000_0000, 0b0000_1111_0000_0000, 0b0000_0110_0000_0000, 0b0000_1111_0000_0000, 0b0000_0110_0000_0000, 0b0000_1111_0000_0000, 0b0001_1111_1000_0000, 0b0011_1111_1100_0000, 0],
    [0b0000_1010_0000_0000, 0b0000_1111_1000_0000, 0b0001_1011_1100_0000, 0b0011_1111_1100_0000, 0b0011_1011_1100_0000, 0b0000_0011_1100_0000, 0b0000_0111_1100_0000, 0b0000_1111_1000_0000, 0b0001_1111_1000_0000, 0b0011_1111_1100_0000, 0b0011_1111_1100_0000, 0],
    [0b0000_0110_0000_0000, 0b0000_1111_0000_0000, 0b0001_1101_1000_0000, 0b0001_1011_1000_0000, 0b0001_1111_1000_0000, 0b0000_1111_0000_0000, 0b0000_0110_0000_0000, 0b0000_1111_0000_0000, 0b0001_1111_1000_0000, 0b0011_1111_1100_0000, 0b0011_1111_1100_0000, 0],
    [0, 0b0011_0110_1100_0000, 0b0011_1111_1100_0000, 0b0001_1111_1000_0000, 0b0000_1111_0000_0000, 0b0000_1111_0000_0000, 0b0000_1111_0000_0000, 0b0000_1111_0000_0000, 0b0001_1111_1000_0000, 0b0011_1111_1100_0000, 0b0011_1111_1100_0000, 0],
    [0b0000_0110_0000_0000, 0b0100_0110_0010_0000, 0b0110_1111_0110_0000, 0b0111_1111_1110_0000, 0b0011_1111_1100_0000, 0b0011_1111_1100_0000, 0b0001_1111_1000_0000, 0b0000_1111_0000_0000, 0b0001_1111_1000_0000, 0b0011_1111_1100_0000, 0b0011_1111_1100_0000, 0],
    [0b0000_0110_0000_0000, 0b0000_1111_0000_0000, 0b0000_0110_0000_0000, 0b0011_0110_1100_0000, 0b0111_1111_1110_0000, 0b0111_1111_1110_0000, 0b0011_1111_1100_0000, 0b0001_1111_1000_0000, 0b0001_1111_1000_0000, 0b0011_1111_1100_0000, 0b0011_1111_1100_0000, 0],
];

fn square(api: &Api, s: &State, at: u8, piece: i8, marks: u8) {
    let p = pal();
    let (x, y) = ((at & 7) as i16 * CELL, TOP + (7 - (at >> 4)) as i16 * CELL);
    let bg = if marks & 4 != 0 { p.ok } else if (at & 7) + (at >> 4) & 1 != 0 { 0x9D35 } else { 0x530E };
    let size = CELL as u16;
    (api.fill_rect)(x, y, size, size, bg);
    if marks & 2 != 0 {
        // Where the last move came from and went.
        (api.fill_rect)(x, y + CELL - 2, size, 2, p.warn);
    }
    if piece != 0 {
        let rows = &PIECES[piece.unsigned_abs() as usize - 1];
        if piece > 0 {
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                clip::sprite(api, TOP, x + 1 + dx, y + 1 + dy, rows, 0x0000);
            }
        }
        clip::sprite(api, TOP, x + 1, y + 1, rows, if piece > 0 { 0xFFFF } else { 0x1082 });
    }
    if marks & 1 != 0 {
        for (dx, dy, w, h) in [(0, 0, size, 2), (0, CELL - 2, size, 2), (0, 0, 2, size), (CELL - 2, 0, 2, size)] {
            (api.fill_rect)(x + dx, y + dy, w, h, if s.phase == Phase::You { p.accent } else { p.dim });
        }
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let full = core::mem::replace(&mut s.full, false);
    if full {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"CHESS", &LEVELS[s.level as usize % 3][2..9]);
        for seen in &mut s.seen {
            unsafe { core::ptr::write_volatile(seen, 0xFF) };
        }
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    let mut sum = 0i32;
    for i in 0..64usize {
        let at = (i / 8 * 16 + i % 8) as u8;
        let piece = s.pos.b[at as usize];
        sum += value(piece) as i32 * piece.signum() as i32;
        let marks = (at == s.at) as u8 | ((at == s.last.0 || at == s.last.1) as u8) << 1 | ((at == s.from) as u8) << 2;
        let look = (piece + 6) as u8 | marks << 4 | ((s.phase == Phase::You) as u8 & marks) << 7;
        if s.seen[i] != look {
            s.seen[i] = look;
            square(api, s, at, piece, marks);
        }
    }
    let x = 8 * CELL + 5;
    (api.fill_rect)(x, 18, W as u16 - x as u16, 56, p.bg);
    let (word, color): (&[u8], u16) = match s.phase {
        Phase::You if check(&s.pos, 1) => (b"CHECK", p.alert),
        Phase::You => (b"YOU", p.ok),
        Phase::Radio => (b"RADIO", p.warn),
        _ => (b"", p.dim),
    };
    text(api, x, 18, word, color, p.bg, F6);
    if s.phase == Phase::Radio {
        (api.fill_rect)(x, 31, (s.next * 38 / s.count.max(1)) as u16, 3, p.warn);
    }
    if s.last.0 != NONE {
        let (a, b) = s.last;
        let name = [b'A' + (a & 7), b'1' + (a >> 4), b'A' + (b & 7), b'1' + (b >> 4)];
        text(api, x, 40, &name, p.text, p.bg, F6);
    }
    // In pawns: who has more.
    let pawns = (sum.abs() + 50) / 100;
    if pawns > 0 {
        let x = text(api, x, 56, if sum > 0 { b"YOU +" } else { b"IT +" }, p.dim, p.bg, F6);
        text(api, x, 56, Num::new(api, pawns as u32).as_bytes(), p.dim, p.bg, F6);
    }
    if full {
        for (i, line) in [b"5 MOVE" as &[u8], b"* BACK", b"MENU"].into_iter().enumerate() {
            text(api, x, 92 + i as i16 * 12, line, p.dim, p.bg, F6);
        }
        match s.phase {
            Phase::Ready(waits) => {
                panel(api, &[(b"YOU ARE WHITE", p.text), (LEVELS[s.level as usize % 3], p.accent), (b"5 NEW GAME", p.text), (if waits { b"MENU GO ON" } else { b"" }, p.dim)]);
            }
            Phase::Over => panel(api, &[(s.words, if s.won { p.ok } else { p.warn }), (b"ANY KEY", p.dim)]),
            _ => {}
        }
    }
}
