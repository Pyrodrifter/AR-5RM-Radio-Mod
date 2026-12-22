//! 2048: slide the tiles; equal tiles merge and add to the score. Reach the
//! 2048 tile to win, then keep going if you like. The best score is kept, also
//! when you leave a game part-way.
//!
//! 2 4 6 8 (or the arrows) slide, MENU pauses, EXIT goes back.
#![no_std]
#![no_main]

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const PKG: &[u8] = b"PUZZLES";
const ID: u8 = 3;

const N: usize = 4;
const TILE: i16 = 24;
const GAP: i16 = 3;
const LEFT: i16 = 4;
const TOP: i16 = BAR + 2;
const SIDE: i16 = LEFT + 4 * TILE + 5 * GAP + 5;
const UNPAINTED: u8 = 0xFF;
/// Exponent of the winning tile (2^11 = 2048).
const WIN: u8 = 11;

const fn rgb(r: u16, g: u16, b: u16) -> u16 {
    ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
}

/// Tile colours by exponent (index 0 unused: empty squares use the theme).
static TILE_BG: [u16; 13] = [
    0,
    rgb(238, 228, 218),
    rgb(237, 224, 200),
    rgb(242, 177, 121),
    rgb(245, 149, 99),
    rgb(246, 124, 95),
    rgb(246, 94, 59),
    rgb(237, 207, 114),
    rgb(237, 204, 97),
    rgb(237, 200, 80),
    rgb(237, 197, 63),
    rgb(237, 194, 46),
    rgb(60, 58, 50),
];
const DARK_TEXT: u16 = rgb(119, 110, 101);
const LIGHT_TEXT: u16 = rgb(249, 246, 242);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ready,
    Playing,
    Paused,
    Won,
    Over,
}

struct Game {
    /// Exponents, 0 = empty, row-major.
    grid: [u8; N * N],
    painted: [u8; N * N],
    phase: Phase,
    won: bool,
    score: u32,
    best: u32,
    have_best: bool,
    new_best: bool,
    rng: Rng,
    full: bool,
    side: bool,
}

static mut GAME: Game = Game {
    grid: [0; N * N],
    painted: [0; N * N],
    phase: Phase::Ready,
    won: false,
    score: 0,
    best: 0,
    have_best: false,
    new_best: false,
    rng: Rng(0),
    full: false,
    side: false,
};

impl Game {
    fn reset(&mut self) {
        self.grid = [0; N * N];
        self.won = false;
        self.score = 0;
        self.new_best = false;
        self.spawn();
        self.spawn();
        self.set_phase(Phase::Ready);
    }

    fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
        self.full = true;
    }

    fn spawn(&mut self) {
        let empty = self.grid.iter().filter(|&&v| v == 0).count() as u32;
        if empty == 0 {
            return;
        }
        let mut k = self.rng.below(empty);
        let v = if self.rng.below(10) == 0 { 2 } else { 1 };
        for t in self.grid.iter_mut() {
            if *t == 0 {
                if k == 0 {
                    *t = v;
                    return;
                }
                k -= 1;
            }
        }
    }

    /// Index of the `i`th square along line `line` when sliding toward `d`.
    fn at(d: Dir, line: usize, i: usize) -> usize {
        match d {
            Dir::Left => line * N + i,
            Dir::Right => line * N + (N - 1 - i),
            Dir::Up => i * N + line,
            Dir::Down => (N - 1 - i) * N + line,
        }
    }

    fn slide(&mut self, d: Dir) {
        let mut moved = false;
        let mut just_won = false;
        for line in 0..N {
            let mut out = [0u8; N];
            let mut n = 0;
            let mut merged = false;
            for i in 0..N {
                let v = self.grid[Self::at(d, line, i)];
                if v == 0 {
                    continue;
                }
                if n > 0 && out[n - 1] == v && !merged {
                    out[n - 1] = v + 1;
                    self.score += 1 << (v + 1);
                    merged = true;
                    if v + 1 == WIN && !self.won {
                        self.won = true;
                        just_won = true;
                    }
                } else {
                    out[n] = v;
                    n += 1;
                    merged = false;
                }
            }
            for i in 0..N {
                let j = Self::at(d, line, i);
                if self.grid[j] != out[i] {
                    self.grid[j] = out[i];
                    moved = true;
                }
            }
        }
        if !moved {
            return;
        }
        self.side = true;
        self.spawn();
        if just_won {
            // Once per game; "keep going" carries on from here.
            self.set_phase(Phase::Won);
        } else {
            self.check_over();
        }
    }

    fn check_over(&mut self) {
        if !self.can_move() {
            self.finish();
            self.set_phase(Phase::Over);
        }
    }

    fn can_move(&self) -> bool {
        for y in 0..N {
            for x in 0..N {
                let v = self.grid[y * N + x];
                if v == 0
                    || (x + 1 < N && self.grid[y * N + x + 1] == v)
                    || (y + 1 < N && self.grid[(y + 1) * N + x] == v)
                {
                    return true;
                }
            }
        }
        false
    }

    /// Saves the score if it's a new best.
    fn finish(&mut self) {
        if self.score > 0 && (!self.have_best || self.score > self.best) {
            self.best = self.score;
            self.have_best = true;
            self.new_best = true;
            scores::save(api(), PKG, ID, self.score);
        }
    }

    fn draw(&mut self, api: &Api) {
        let p = pal();
        if self.full {
            (api.fill_rect)(0, BAR, W as u16, (H - BAR) as u16, p.bg);
            bar(api, b"2048");
            let size = 4 * TILE + 5 * GAP;
            (api.fill_rect)(LEFT, TOP, size as u16, size as u16, p.card_hi);
            text(api, SIDE, 22, b"SCORE", p.dim, p.bg, F5);
            text(api, SIDE, 56, b"BEST", p.dim, p.bg, F5);
            self.painted.fill(UNPAINTED);
            self.side = true;
        }
        if self.side {
            self.side = false;
            let best = self.best.max(self.score);
            for (y, v) in [(32, self.score), (66, best)] {
                (api.fill_rect)(SIDE, y, (W - SIDE) as u16, 10, p.bg);
                text(api, SIDE, y, Num::new(api, v).as_bytes(), p.text, p.bg, F6);
            }
        }
        for i in 0..N * N {
            let v = self.grid[i];
            if v == self.painted[i] {
                continue;
            }
            self.painted[i] = v;
            let x = LEFT + GAP + (i % N) as i16 * (TILE + GAP);
            let y = TOP + GAP + (i / N) as i16 * (TILE + GAP);
            let bg = if v == 0 { p.card } else { TILE_BG[(v as usize).min(12)] };
            (api.fill_rect)(x, y, TILE as u16, TILE as u16, bg);
            if v > 0 {
                let num = Num::new(api, 1 << v);
                let digits = num.as_bytes();
                let fg = if v <= 2 { DARK_TEXT } else { LIGHT_TEXT };
                let (font, h) = match digits.len() {
                    1 | 2 => (F9, 18),
                    3 | 4 => (F6, 10),
                    _ => (F5, 8),
                };
                text_center(api, x + TILE / 2, y + (TILE - h) / 2, digits, fg, bg, font);
            }
        }
        if self.full {
            self.full = false;
            let score = Line::new().s(b"SCORE ").n(api, self.score);
            let hi = Line::new().s(b"BEST ").n(api, self.best);
            match self.phase {
                Phase::Ready => panel(
                    api,
                    &[
                        (b"2048", p.accent),
                        (b"2 4 6 8 SLIDE", p.text),
                        (b"JOIN EQUAL TILES", p.text),
                        (b"5 START", p.text),
                    ],
                ),
                Phase::Paused => panel(
                    api,
                    &[(b"PAUSED", p.accent), (b"5 RESUME", p.text), (b"EXIT QUIT", p.dim)],
                ),
                Phase::Won => panel(
                    api,
                    &[(b"2048!", p.ok), (score.as_bytes(), p.text), (b"5 KEEP GOING", p.text)],
                ),
                Phase::Over => panel(
                    api,
                    &[
                        (b"NO MORE MOVES", p.alert),
                        (score.as_bytes(), p.text),
                        if self.new_best { (b"NEW HIGH SCORE!", p.ok) } else { (hi.as_bytes(), p.dim) },
                        (b"5 PLAY AGAIN", p.text),
                    ],
                ),
                Phase::Playing => {}
            }
        }
    }
}

static mut API_PTR: *const Api = core::ptr::null();

fn api() -> &'static Api {
    unsafe { &*API_PTR }
}

#[no_mangle]
pub extern "C" fn app_entry(api: &Api, ev: AppEvent) -> AppResult {
    load_theme(api);
    unsafe {
        API_PTR = api as *const Api;
    }
    let g = unsafe { &mut *core::ptr::addr_of_mut!(GAME) };
    match ev {
        AppEvent::Enter => {
            g.rng.seed(api);
            match scores::get(api, PKG, ID) {
                Some(best) => {
                    g.best = best;
                    g.have_best = true;
                }
                None => g.have_best = false,
            }
            g.reset();
            (api.set_backlight_hold)(true);
        }
        AppEvent::Leave => (api.set_backlight_hold)(false),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => {
            if g.phase != Phase::Over {
                g.finish();
            }
            return to_menu(api, ID - 1);
        }
        AppEvent::Key { id, kind: PRESS } => match (g.phase, id) {
            (Phase::Playing, KEY_MENU) => g.set_phase(Phase::Paused),
            (Phase::Playing, _) => {
                if let Some(d) = Dir::of_key(id) {
                    g.slide(d);
                }
            }
            (Phase::Ready | Phase::Paused, 5 | KEY_MENU) => g.set_phase(Phase::Playing),
            (Phase::Won, 5 | KEY_MENU) => {
                g.set_phase(Phase::Playing);
                g.check_over();
            }
            (Phase::Ready, _) => {
                if let Some(d) = Dir::of_key(id) {
                    g.set_phase(Phase::Playing);
                    g.slide(d);
                }
            }
            (Phase::Over, 5 | KEY_MENU) => {
                g.rng.seed(api);
                g.reset();
                g.set_phase(Phase::Playing);
            }
            _ => {}
        },
        AppEvent::Tick { .. } => {}
        AppEvent::Draw => g.draw(api),
        _ => {}
    }
    AppResult::Continue
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    unsafe {
        let ptr = API_PTR;
        if !ptr.is_null() {
            ((*ptr).app_fault)(0);
        }
    }
    loop {}
}
