//! SNAKE II: eat, grow, don't bite yourself or the wall. Every fifth meal a
//! bonus bug appears for a short while; the sooner you catch it, the more it
//! is worth. The snake speeds up as it grows.
//!
//! 2 4 6 8 (or the arrows) steer, 5 starts, MENU pauses, EXIT goes back.
#![no_std]
#![no_main]

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const PKG: &[u8] = b"ARCADE";
const ID: u8 = 1;

const COLS: usize = 26;
const ROWS: usize = 18;
const CELLS: usize = COLS * ROWS;
const PITCH: i16 = 6;
const LEFT: i16 = 2;
const TOP: i16 = 17;
const START_LEN: u16 = 4;

const EMPTY: u8 = 0;
const BODY: u8 = 1;
const HEAD: u8 = 2;
const FOOD: u8 = 3;
const BONUS: u8 = 4;
const UNPAINTED: u8 = 0xFF;
const NO_CELL: u16 = 0xFFFF;

/// Steps a bonus bug stays on the board.
const BONUS_STEPS: u16 = 40;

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
    /// Ring buffer of body cells, tail first.
    body: [u16; CELLS],
    tail: u16,
    len: u16,
    phase: Phase,
    dir: Dir,
    /// Up to two buffered turns, so a quick double tap still turns twice.
    queue: [Dir; 2],
    queued: u8,
    acc: u32,
    score: u32,
    best: u32,
    have_best: bool,
    new_best: bool,
    eaten: u16,
    bonus_cell: u16,
    bonus_left: u16,
    rng: Rng,
    full: bool,
    score_dirty: bool,
}

static mut GAME: Game = Game {
    board: [EMPTY; CELLS],
    painted: [EMPTY; CELLS],
    body: [0; CELLS],
    tail: 0,
    len: 0,
    phase: Phase::Ready,
    dir: Dir::Up,
    queue: [Dir::Up; 2],
    queued: 0,
    acc: 0,
    score: 0,
    best: 0,
    have_best: false,
    new_best: false,
    eaten: 0,
    bonus_cell: 0,
    bonus_left: 0,
    rng: Rng(0),
    full: false,
    score_dirty: false,
};

impl Game {
    fn reset(&mut self) {
        self.board.fill(EMPTY);
        self.tail = 0;
        self.len = START_LEN;
        self.dir = Dir::Right;
        self.queued = 0;
        self.acc = 0;
        self.score = 0;
        self.new_best = false;
        self.eaten = 0;
        self.bonus_cell = NO_CELL;
        let start = (ROWS / 2 * COLS + 4) as u16;
        for i in 0..START_LEN {
            self.body[i as usize] = start + i;
            self.board[(start + i) as usize] = BODY;
        }
        self.board[(start + START_LEN - 1) as usize] = HEAD;
        self.spawn(FOOD);
        self.set_phase(Phase::Ready);
    }

    fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
        self.full = true;
    }

    fn head(&self) -> u16 {
        self.body[((self.tail + self.len - 1) as usize) % CELLS]
    }

    fn steer(&mut self, d: Dir) {
        let last = if self.queued > 0 { self.queue[self.queued as usize - 1] } else { self.dir };
        if self.queued < 2 && d != last && d != last.opposite() {
            self.queue[self.queued as usize] = d;
            self.queued += 1;
        }
    }

    /// Puts `tile` on a random empty cell.
    fn spawn(&mut self, tile: u8) -> u16 {
        let mut i = self.rng.below(CELLS as u32) as usize;
        for _ in 0..CELLS {
            if self.board[i] == EMPTY {
                self.board[i] = tile;
                return i as u16;
            }
            i = (i + 1) % CELLS;
        }
        NO_CELL
    }

    /// Step period in 100 us units: 180 ms, down to 80 ms.
    fn period(&self) -> u32 {
        1800u32.saturating_sub(self.eaten as u32 * 25).max(800)
    }

    fn tick(&mut self, dt: u32) {
        if self.phase != Phase::Playing {
            return;
        }
        self.acc += dt;
        while self.acc >= self.period() && self.phase == Phase::Playing {
            self.acc -= self.period();
            self.step();
        }
    }

    fn step(&mut self) {
        if self.queued > 0 {
            self.dir = self.queue[0];
            self.queue[0] = self.queue[1];
            self.queued -= 1;
        }
        let head = self.head() as usize;
        let col = (head % COLS) as i16 + self.dir.dx();
        let row = (head / COLS) as i16 + self.dir.dy();
        if col < 0 || col >= COLS as i16 || row < 0 || row >= ROWS as i16 {
            self.game_over();
            return;
        }
        let next = row as usize * COLS + col as usize;
        let tail = self.body[self.tail as usize] as usize;
        let hit = self.board[next];
        if hit == BODY && next != tail {
            self.game_over();
            return;
        }
        self.board[head] = BODY;
        self.body[((self.tail + self.len) as usize) % CELLS] = next as u16;
        if hit == FOOD {
            self.len += 1;
            self.eaten += 1;
            self.score += 5 + self.eaten as u32 / 5;
            self.score_dirty = true;
        } else {
            self.board[tail] = EMPTY;
            self.tail = ((self.tail + 1) as usize % CELLS) as u16;
        }
        if hit == BONUS {
            self.score += 10 + self.bonus_left as u32 * 2;
            self.score_dirty = true;
            self.bonus_cell = NO_CELL;
        }
        self.board[next] = HEAD;
        if hit == FOOD {
            if self.spawn(FOOD) == NO_CELL {
                self.game_over();
                return;
            }
            if self.eaten % 5 == 0 && self.bonus_cell == NO_CELL {
                self.bonus_cell = self.spawn(BONUS);
                self.bonus_left = BONUS_STEPS;
            }
        }
        if self.bonus_cell != NO_CELL {
            self.bonus_left -= 1;
            if self.bonus_left == 0 {
                self.board[self.bonus_cell as usize] = EMPTY;
                self.bonus_cell = NO_CELL;
            }
        }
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

    fn draw(&mut self, api: &Api) {
        let p = pal();
        if self.full {
            (api.fill_rect)(0, BAR, W as u16, (H - BAR) as u16, p.bg);
            bar(api, b"SNAKE II");
            let w = COLS as i16 * PITCH + 1;
            let h = ROWS as i16 * PITCH + 1;
            frame(api, LEFT - 1, TOP - 1, w + 1, h + 1, p.card_hi);
            self.painted.fill(UNPAINTED);
            self.score_dirty = true;
        }
        if self.score_dirty {
            self.score_dirty = false;
            bar_value(api, b"", self.score, 50);
        }
        for i in 0..CELLS {
            let t = self.board[i];
            if t == self.painted[i] || (t == EMPTY && self.painted[i] == UNPAINTED && self.full) {
                self.painted[i] = t;
                continue;
            }
            self.painted[i] = t;
            let x = LEFT + (i % COLS) as i16 * PITCH;
            let y = TOP + (i / COLS) as i16 * PITCH;
            match t {
                BODY => (api.fill_rect)(x, y, 5, 5, p.ok),
                HEAD => (api.fill_rect)(x, y, 5, 5, p.accent),
                FOOD => {
                    (api.fill_rect)(x, y, 5, 5, p.bg);
                    (api.fill_rect)(x + 1, y, 3, 5, p.warn);
                    (api.fill_rect)(x, y + 1, 5, 3, p.warn);
                }
                BONUS => {
                    (api.fill_rect)(x, y, 5, 5, p.alert);
                    (api.fill_rect)(x + 2, y + 1, 1, 3, p.bg);
                }
                _ => (api.fill_rect)(x, y, 5, 5, p.bg),
            }
        }
        if self.full {
            self.full = false;
            let hi = Line::new().s(b"HI ").n(api, self.best);
            let score = Line::new().s(b"SCORE ").n(api, self.score);
            match self.phase {
                Phase::Ready => panel(
                    api,
                    &[
                        (b"SNAKE II", p.accent),
                        (b"2 4 6 8 STEER", p.text),
                        (b"5 START", p.text),
                        (hi.as_bytes(), p.dim),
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

fn frame(api: &Api, x: i16, y: i16, w: i16, h: i16, c: u16) {
    (api.fill_rect)(x, y, w as u16, 1, c);
    (api.fill_rect)(x, y + h - 1, w as u16, 1, c);
    (api.fill_rect)(x, y, 1, h as u16, c);
    (api.fill_rect)(x + w - 1, y, 1, h as u16, c);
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
        AppEvent::Key { id, kind: PRESS } => match (g.phase, id) {
            (Phase::Playing, KEY_MENU) => g.set_phase(Phase::Paused),
            (Phase::Playing, _) => {
                if let Some(d) = Dir::of_key(id) {
                    g.steer(d);
                }
            }
            (Phase::Paused, 5 | KEY_MENU) => g.set_phase(Phase::Playing),
            (Phase::Ready, 5 | KEY_MENU) => g.set_phase(Phase::Playing),
            (Phase::Ready, _) => {
                if let Some(d) = Dir::of_key(id) {
                    g.steer(d);
                    g.set_phase(Phase::Playing);
                }
            }
            (Phase::Over, 5 | KEY_MENU) => {
                g.rng.seed(api);
                g.reset();
                g.set_phase(Phase::Playing);
            }
            _ => {}
        },
        AppEvent::Tick { dt_100us } => g.tick(dt_100us),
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
