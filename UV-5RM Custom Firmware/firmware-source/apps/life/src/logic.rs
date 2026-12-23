//! LIFE: Conway's game of life. A cell lives on with two or three neighbors, and starts with
//! three. The edges join up.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

pub const COLS: usize = 40;
pub const ROWS: usize = 28;
pub const TOP: i16 = 16;
const CELL: i16 = 4;
const MASK: u64 = (1 << COLS) - 1;

/// A bit for each cell, a row at a time.
pub type Grid = [u64; ROWS];

/// Name, first row, and the rows.
static PATTERNS: [(&[u8], u8, &[u64]); 6] = [
    (b"GLIDER", 4, &[0x10, 0x20, 0x38]),
    (b"SPACESHIP", 10, &[0x120, 0x10, 0x110, 0xf0]),
    (b"PULSAR", 7, &[0xe38000, 0x0, 0x2142000, 0x2142000, 0x2142000, 0xe38000, 0x0, 0xe38000, 0x2142000, 0x2142000, 0x2142000, 0x0, 0xe38000]),
    (b"R-PENTOMINO", 12, &[0x180000, 0xc0000, 0x80000]),
    (b"ACORN", 12, &[0x20000, 0x80000, 0x730000]),
    (b"GLIDER GUN", 2, &[0x4000000, 0x5000000, 0x3000c0c000, 0x3000c22000, 0xc4100c, 0x50d100c, 0x4041000, 0x22000, 0xc000]),
];

pub fn pattern(i: usize) -> Grid {
    let mut g = [0; ROWS];
    let (_, top, rows) = PATTERNS[i];
    for (y, row) in rows.iter().enumerate() {
        g[top as usize + y] = *row;
    }
    g
}

/// The next generation. Counts the neighbors of a whole row at once, in three bits; eight
/// of them comes out as none, and the cell dies either way.
pub fn step(g: &Grid) -> Grid {
    let mut out = [0; ROWS];
    for y in 0..ROWS {
        let (mut ones, mut twos, mut fours) = (0, 0, 0);
        for (k, &at) in [if y == 0 { ROWS - 1 } else { y - 1 }, y, if y == ROWS - 1 { 0 } else { y + 1 }].iter().enumerate() {
            let row = g[at];
            for (side, bits) in [row << 1 | row >> (COLS - 1), row >> 1 | row << (COLS - 1), row].into_iter().enumerate() {
                if k != 1 || side != 2 {
                    let carry = ones & bits;
                    ones ^= bits;
                    fours ^= twos & carry;
                    twos ^= carry;
                }
            }
        }
        out[y] = twos & !fours & (ones | g[y]) & MASK;
    }
    out
}

struct State {
    grid: Grid,
    /// What's on the screen.
    shown: Grid,
    /// 0 is a random one.
    which: usize,
    generation: u32,
    speed: u8,
    paused: bool,
    time: u32,
    rng: Rng,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State {
    grid: [0; ROWS],
    shown: [0; ROWS],
    which: 0,
    generation: 0,
    speed: 2,
    paused: false,
    time: 0,
    rng: Rng::new(),
    full: true,
    dirty: true,
};
/// Between generations.
static SPEEDS: [u32; 5] = [8_000, 4_000, 2_000, 1_000, 500];

fn state() -> &'static mut State {
    unsafe { &mut *core::ptr::addr_of_mut!(STATE) }
}

/// For the tests.
#[allow(dead_code)]
pub fn now() -> &'static Grid {
    &state().grid
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = state();
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            s.speed = 2;
            choose(api, s, 0);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS } => match id {
            0..=6 => choose(api, s, id as usize),
            KEY_MENU => {
                s.paused = !s.paused;
                s.full = true;
            }
            KEY_POUND => {
                s.full |= !s.paused;
                s.paused = true;
                forward(s);
            }
            KEY_UP => s.speed = (s.speed + 1).min(SPEEDS.len() as u8 - 1),
            KEY_DOWN => s.speed = s.speed.saturating_sub(1),
            _ => {}
        },
        AppEvent::Tick { dt_100us } if !s.paused => {
            s.time += dt_100us;
            if s.time >= SPEEDS[s.speed as usize] {
                s.time = 0;
                forward(s);
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn forward(s: &mut State) {
    s.grid = step(&s.grid);
    s.generation += 1;
    s.dirty = true;
}

fn choose(api: &Api, s: &mut State, which: usize) {
    s.which = which;
    if which > 0 {
        s.grid = pattern(which - 1);
    } else {
        s.rng.seed(api);
        for row in &mut s.grid {
            // About a third of them.
            let mut some = || (s.rng.next() as u64) << 20 ^ s.rng.next() as u64;
            *row = some() & (some() | some() & some()) & MASK;
        }
    }
    (s.generation, s.time, s.paused, s.full) = (0, 0, false, true);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, if s.which == 0 { b"LIFE" } else { PATTERNS[s.which - 1].0 }, if s.paused { b"PAUSED" } else { b"" });
        s.shown = [0; ROWS];
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    for y in 0..ROWS {
        let (row, changed) = (s.grid[y], s.grid[y] ^ s.shown[y]);
        if changed != 0 {
            for x in 0..COLS {
                if changed >> x & 1 != 0 {
                    let color = if row >> x & 1 != 0 { p.accent } else { p.bg };
                    (api.fill_rect)(x as i16 * CELL, TOP + y as i16 * CELL, 3, 3, color);
                }
            }
            s.shown[y] = row;
        }
    }
    if !s.paused {
        let n = Num::new(api, s.generation);
        text_right(api, W - 4, 2, n.as_bytes(), p.dim, p.bg, F6);
    }
}
