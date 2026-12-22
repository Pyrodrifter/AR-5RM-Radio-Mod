//! BLOCKS: falling-block puzzle on a 10x20 well. Seven pieces from a shuffled
//! bag, a ghost showing where the piece lands, classic line scores
//! (40/100/300/1200 x level) and a level up every 10 lines.
//!
//! 4 6 move (hold to slide), 2 5 or Up rotate, 8 or Down soft drop,
//! 0 hard drop, MENU pauses, EXIT goes back.
#![no_std]
#![no_main]

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const PKG: &[u8] = b"PUZZLES";
const ID: u8 = 1;

const COLS: usize = 10;
const ROWS: usize = 20;
const CELLS: usize = COLS * ROWS;
const PITCH: i16 = 5;
const LEFT: i16 = 10;
const TOP: i16 = 21;
const SIDE: i16 = 74;

const GHOST: u8 = 8;
const UNPAINTED: u8 = 0xFF;

/// Auto-repeat for held 4/6: first repeat after 170 ms, then every 50 ms.
const DAS: i32 = 1700;
const ARR: i32 = 500;
const SOFT_DROP: i32 = 400;
const LOCK_DELAY: i32 = 4000;

/// 4x4 masks for each piece and rotation, top row in the high nibble.
static SHAPES: [[u16; 4]; 7] = [
    [0x0F00, 0x2222, 0x00F0, 0x4444], // I
    [0x8E00, 0x6440, 0x0E20, 0x44C0], // J
    [0x2E00, 0x4460, 0x0E80, 0xC440], // L
    [0x6600, 0x6600, 0x6600, 0x6600], // O
    [0x6C00, 0x4620, 0x06C0, 0x8C40], // S
    [0x4E00, 0x4640, 0x0E40, 0x4C40], // T
    [0xC600, 0x2640, 0x0C60, 0x4C80], // Z
];

const fn rgb(r: u16, g: u16, b: u16) -> u16 {
    ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
}

static COLORS: [u16; 7] = [
    rgb(0, 200, 220),
    rgb(60, 110, 255),
    rgb(255, 150, 40),
    rgb(240, 210, 40),
    rgb(70, 210, 90),
    rgb(180, 90, 230),
    rgb(240, 70, 70),
];

fn filled(mask: u16, r: i16, c: i16) -> bool {
    mask & (0x8000 >> (r * 4 + c)) != 0
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ready,
    Playing,
    Paused,
    Over,
}

struct Game {
    board: [u8; CELLS],
    painted: [u8; CELLS],
    kind: u8,
    rot: u8,
    px: i16,
    py: i16,
    next: u8,
    bag: [u8; 7],
    bag_left: u8,
    phase: Phase,
    fall: i32,
    lock: i32,
    grounded: bool,
    das_dir: i16,
    das: i32,
    score: u32,
    lines: u32,
    best: u32,
    have_best: bool,
    new_best: bool,
    held: Held,
    rng: Rng,
    full: bool,
    side: bool,
    next_dirty: bool,
}

static mut GAME: Game = Game {
    board: [0; CELLS],
    painted: [0; CELLS],
    kind: 0,
    rot: 0,
    px: 0,
    py: 0,
    next: 0,
    bag: [0; 7],
    bag_left: 0,
    phase: Phase::Ready,
    fall: 0,
    lock: 0,
    grounded: false,
    das_dir: 0,
    das: 0,
    score: 0,
    lines: 0,
    best: 0,
    have_best: false,
    new_best: false,
    held: Held::new(),
    rng: Rng(0),
    full: false,
    side: false,
    next_dirty: false,
};

impl Game {
    fn reset(&mut self) {
        self.board.fill(0);
        self.bag_left = 0;
        self.score = 0;
        self.lines = 0;
        self.new_best = false;
        self.das_dir = 0;
        self.next = self.draw_bag();
        self.spawn();
        self.set_phase(Phase::Ready);
    }

    fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
        self.full = true;
    }

    fn level(&self) -> u32 {
        self.lines / 10
    }

    fn draw_bag(&mut self) -> u8 {
        if self.bag_left == 0 {
            for i in 0..7 {
                self.bag[i] = i as u8;
            }
            for i in (1..7).rev() {
                let j = self.rng.below(i as u32 + 1) as usize;
                self.bag.swap(i, j);
            }
            self.bag_left = 7;
        }
        self.bag_left -= 1;
        self.bag[self.bag_left as usize]
    }

    fn fits(&self, kind: u8, rot: u8, px: i16, py: i16) -> bool {
        let mask = SHAPES[kind as usize][rot as usize & 3];
        for r in 0..4 {
            for c in 0..4 {
                if !filled(mask, r, c) {
                    continue;
                }
                let (x, y) = (px + c, py + r);
                if x < 0 || x >= COLS as i16 || y >= ROWS as i16 {
                    return false;
                }
                if y >= 0 && self.board[y as usize * COLS + x as usize] != 0 {
                    return false;
                }
            }
        }
        true
    }

    fn spawn(&mut self) {
        self.kind = self.next;
        self.next = self.draw_bag();
        self.next_dirty = true;
        self.rot = 0;
        self.px = 3;
        self.py = if self.kind == 0 { -1 } else { 0 };
        self.fall = 0;
        self.lock = 0;
        self.grounded = false;
        if !self.fits(self.kind, self.rot, self.px, self.py) {
            self.game_over();
        }
    }

    fn shift(&mut self, dx: i16) -> bool {
        if self.fits(self.kind, self.rot, self.px + dx, self.py) {
            self.px += dx;
            true
        } else {
            false
        }
    }

    fn rotate(&mut self) {
        let rot = (self.rot + 1) & 3;
        for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (-2, 0), (2, 0), (0, -1)] {
            if self.fits(self.kind, rot, self.px + dx, self.py + dy) {
                self.rot = rot;
                self.px += dx;
                self.py += dy;
                return;
            }
        }
    }

    fn hard_drop(&mut self) {
        while self.fits(self.kind, self.rot, self.px, self.py + 1) {
            self.py += 1;
            self.score += 2;
        }
        self.side = true;
        self.settle();
    }

    fn ghost_y(&self) -> i16 {
        let mut y = self.py;
        while self.fits(self.kind, self.rot, self.px, y + 1) {
            y += 1;
        }
        y
    }

    /// Locks the piece, clears lines and brings in the next one.
    fn settle(&mut self) {
        let mask = SHAPES[self.kind as usize][self.rot as usize];
        for r in 0..4 {
            for c in 0..4 {
                let y = self.py + r;
                if filled(mask, r, c) && y >= 0 {
                    self.board[y as usize * COLS + (self.px + c) as usize] = self.kind + 1;
                }
            }
        }
        let mut cleared = 0;
        let mut row = ROWS as i16 - 1;
        while row >= 0 {
            let start = row as usize * COLS;
            if self.board[start..start + COLS].iter().all(|&b| b != 0) {
                // A plain loop: copy_within would pull in a 1.4 KB memmove.
                let mut i = start + COLS - 1;
                while i >= COLS {
                    self.board[i] = self.board[i - COLS];
                    i -= 1;
                }
                self.board[..COLS].fill(0);
                cleared += 1;
            } else {
                row -= 1;
            }
        }
        if cleared > 0 {
            self.score += [0, 40, 100, 300, 1200][cleared] * (self.level() + 1);
            self.lines += cleared as u32;
            self.side = true;
        }
        self.spawn();
    }

    fn game_over(&mut self) {
        if self.score > 0 && (!self.have_best || self.score > self.best) {
            self.best = self.score;
            self.have_best = true;
            self.new_best = true;
            scores::save(api(), PKG, ID, self.score);
        }
        self.set_phase(Phase::Over);
    }

    fn tick(&mut self, dt: u32) {
        if self.phase != Phase::Playing {
            return;
        }
        let dt = dt as i32;
        if self.das_dir != 0 {
            self.das -= dt;
            while self.das <= 0 {
                self.das += ARR;
                self.shift(self.das_dir);
            }
        }
        let soft = self.held.has(8) || self.held.has(KEY_DOWN);
        let period = if soft { SOFT_DROP } else { (8000 - self.level() as i32 * 700).max(800) };
        if self.fits(self.kind, self.rot, self.px, self.py + 1) {
            self.grounded = false;
            self.fall += dt;
            while self.fall >= period {
                self.fall -= period;
                if !self.fits(self.kind, self.rot, self.px, self.py + 1) {
                    break;
                }
                self.py += 1;
                if soft {
                    self.score += 1;
                    self.side = true;
                }
            }
        } else {
            if !self.grounded {
                self.grounded = true;
                self.lock = 0;
            }
            self.lock += dt;
            if self.lock >= LOCK_DELAY || soft {
                self.settle();
            }
        }
    }

    fn view(&self, i: usize, ghost: i16, mask: u16) -> u8 {
        let (x, y) = ((i % COLS) as i16, (i / COLS) as i16);
        let (c, r) = (x - self.px, y - self.py);
        if self.phase != Phase::Over && (0..4).contains(&c) && (0..4).contains(&r) && filled(mask, r, c) {
            return self.kind + 1;
        }
        let r = y - ghost;
        if self.phase == Phase::Playing && (0..4).contains(&c) && (0..4).contains(&r) && filled(mask, r, c) && self.board[i] == 0 {
            return GHOST;
        }
        self.board[i]
    }

    fn draw(&mut self, api: &Api) {
        let p = pal();
        if self.full {
            (api.fill_rect)(0, BAR, W as u16, (H - BAR) as u16, p.bg);
            bar(api, b"BLOCKS");
            let w = COLS as i16 * PITCH + 3;
            let h = ROWS as i16 * PITCH + 3;
            (api.fill_rect)(LEFT - 2, TOP - 2, w as u16, h as u16, p.card_hi);
            (api.fill_rect)(LEFT - 1, TOP - 1, (w - 2) as u16, (h - 2) as u16, p.bg);
            text(api, SIDE, 18, b"NEXT", p.dim, p.bg, F5);
            text(api, SIDE, 52, b"SCORE", p.dim, p.bg, F5);
            text(api, SIDE, 76, b"LINES", p.dim, p.bg, F5);
            text(api, SIDE, 100, b"LEVEL", p.dim, p.bg, F5);
            self.painted.fill(UNPAINTED);
            self.side = true;
            self.next_dirty = true;
        }
        if self.side {
            self.side = false;
            bar_value(api, b"HI", self.best, 70);
            for (y, v) in [(61, self.score), (85, self.lines), (109, self.level() + 1)] {
                (api.fill_rect)(SIDE, y, (W - SIDE) as u16, 10, p.bg);
                text(api, SIDE, y, Num::new(api, v).as_bytes(), p.text, p.bg, F6);
            }
        }
        if self.next_dirty {
            self.next_dirty = false;
            (api.fill_rect)(SIDE, 28, 20, 20, p.bg);
            let mask = SHAPES[self.next as usize][0];
            for r in 0..4 {
                for c in 0..4 {
                    if filled(mask, r, c) {
                        (api.fill_rect)(SIDE + c * PITCH, 28 + r * PITCH, 4, 4, COLORS[self.next as usize]);
                    }
                }
            }
        }
        let ghost = self.ghost_y();
        let mask = SHAPES[self.kind as usize][self.rot as usize];
        for i in 0..CELLS {
            let v = self.view(i, ghost, mask);
            if v == self.painted[i] || (v == 0 && self.painted[i] == UNPAINTED && self.full) {
                self.painted[i] = v;
                continue;
            }
            self.painted[i] = v;
            let x = LEFT + (i % COLS) as i16 * PITCH;
            let y = TOP + (i / COLS) as i16 * PITCH;
            let c = match v {
                0 => p.bg,
                GHOST => p.card_hi,
                _ => COLORS[v as usize - 1],
            };
            (api.fill_rect)(x, y, 4, 4, c);
        }
        if self.full {
            self.full = false;
            let hi = Line::new().s(b"HI ").n(api, self.best);
            let score = Line::new().s(b"SCORE ").n(api, self.score);
            match self.phase {
                Phase::Ready => panel(
                    api,
                    &[
                        (b"BLOCKS", p.accent),
                        (b"4 6 MOVE", p.text),
                        (b"2 5 ROTATE", p.text),
                        (b"8 SOFT  0 HARD", p.text),
                        (b"5 START", p.text),
                    ],
                ),
                Phase::Paused => panel(
                    api,
                    &[(b"PAUSED", p.accent), (b"5 RESUME", p.text), (b"EXIT QUIT", p.dim)],
                ),
                Phase::Over => panel(
                    api,
                    &[
                        (b"GAME OVER", p.alert),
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
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return to_menu(api, ID - 1),
        AppEvent::Key { id, kind } => {
            g.held.update(id, kind);
            if kind == RELEASE && ((id == 4 && g.das_dir == -1) || (id == 6 && g.das_dir == 1)) {
                g.das_dir = 0;
            }
            if kind == PRESS {
                match (g.phase, id) {
                    (Phase::Playing, KEY_MENU) => g.set_phase(Phase::Paused),
                    (Phase::Playing, 4 | 6) => {
                        let d = if id == 4 { -1 } else { 1 };
                        g.shift(d);
                        g.das_dir = d;
                        g.das = DAS;
                    }
                    (Phase::Playing, 2 | 5 | KEY_UP) => g.rotate(),
                    (Phase::Playing, 0) => g.hard_drop(),
                    (Phase::Paused | Phase::Ready, 5 | KEY_MENU) => {
                        g.held.clear();
                        g.set_phase(Phase::Playing);
                    }
                    (Phase::Over, 5 | KEY_MENU) => {
                        g.reset();
                        g.set_phase(Phase::Playing);
                    }
                    _ => {}
                }
            }
        }
        AppEvent::Tick { dt_100us } => g.tick(dt_100us),
        AppEvent::Draw => g.draw(api),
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
