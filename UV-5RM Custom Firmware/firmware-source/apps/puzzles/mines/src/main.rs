//! MINESWEEPER: 16x12 board, 30 mines. The first square you open is always
//! safe. Opening a number whose mines are all flagged opens its neighbours.
//! The best time is kept.
//!
//! 2 4 6 8 (or the arrows) move, 5 opens, 0 or # flags, MENU pauses,
//! EXIT goes back.
#![no_std]
#![no_main]

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const PKG: &[u8] = b"PUZZLES";
const ID: u8 = 2;

const COLS: i16 = 16;
const ROWS: i16 = 12;
const CELLS: usize = (COLS * ROWS) as usize;
const MINES: u8 = 30;
const PITCH: i16 = 9;
const LEFT: i16 = 8;
const TOP: i16 = 17;

// Cell bits.
const COUNT: u8 = 0x0F;
const MINE: u8 = 0x10;
const OPEN: u8 = 0x20;
const FLAG: u8 = 0x40;

// What a cell looks like; 0..=8 is an opened square with that count.
const HIDDEN: u8 = 9;
const FLAGGED: u8 = 10;
const SHOW_MINE: u8 = 11;
const BLOWN: u8 = 12;
const WRONG_FLAG: u8 = 13;
const CURSOR: u8 = 0x80;
const UNPAINTED: u8 = 0xFF;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ready,
    Playing,
    Paused,
    Won,
    Lost,
}

struct Game {
    cells: [u8; CELLS],
    painted: [u8; CELLS],
    stack: [u8; CELLS],
    cx: i16,
    cy: i16,
    phase: Phase,
    placed: bool,
    opened: u8,
    flags: u8,
    blown: u8,
    time: u32,
    best: u32,
    have_best: bool,
    new_best: bool,
    rng: Rng,
    full: bool,
    hud: bool,
    shown_secs: u32,
}

static mut GAME: Game = Game {
    cells: [0; CELLS],
    painted: [0; CELLS],
    stack: [0; CELLS],
    cx: 0,
    cy: 0,
    phase: Phase::Ready,
    placed: false,
    opened: 0,
    flags: 0,
    blown: 0,
    time: 0,
    best: 0,
    have_best: false,
    new_best: false,
    rng: Rng(0),
    full: false,
    hud: false,
    shown_secs: 0,
};

fn idx(x: i16, y: i16) -> usize {
    (y * COLS + x) as usize
}

/// Calls `f` for each neighbour of (x, y) that is on the board.
fn around(x: i16, y: i16, mut f: impl FnMut(usize)) {
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (nx, ny) = (x + dx, y + dy);
            if (dx != 0 || dy != 0) && nx >= 0 && nx < COLS && ny >= 0 && ny < ROWS {
                f(idx(nx, ny));
            }
        }
    }
}

impl Game {
    fn reset(&mut self) {
        self.cells.fill(0);
        self.cx = COLS / 2;
        self.cy = ROWS / 2;
        self.placed = false;
        self.opened = 0;
        self.flags = 0;
        self.time = 0;
        self.shown_secs = 0;
        self.new_best = false;
        self.set_phase(Phase::Ready);
    }

    fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
        self.full = true;
    }

    /// Lays the mines, keeping the 3x3 around the first opened square clear.
    fn place(&mut self, sx: i16, sy: i16) {
        let mut left = MINES;
        while left > 0 {
            let i = self.rng.below(CELLS as u32) as usize;
            let (x, y) = (i as i16 % COLS, i as i16 / COLS);
            if self.cells[i] & MINE != 0 || ((x - sx).abs() <= 1 && (y - sy).abs() <= 1) {
                continue;
            }
            self.cells[i] |= MINE;
            left -= 1;
        }
        for y in 0..ROWS {
            for x in 0..COLS {
                let mut n = 0;
                let cells = &self.cells;
                around(x, y, |j| n += (cells[j] & MINE != 0) as u8);
                self.cells[idx(x, y)] |= n;
            }
        }
        self.placed = true;
    }

    /// Opens a square, flooding out from blanks. Returns false on a mine.
    fn open(&mut self, start: usize) -> bool {
        if self.cells[start] & (OPEN | FLAG) != 0 {
            return true;
        }
        if self.cells[start] & MINE != 0 {
            self.blown = start as u8;
            return false;
        }
        // Squares are marked open as they are queued, so each is queued once
        // and the stack never holds more than the board.
        self.cells[start] |= OPEN;
        self.opened += 1;
        self.stack[0] = start as u8;
        let mut top = 1;
        while top > 0 {
            top -= 1;
            let i = self.stack[top] as usize;
            if self.cells[i] & COUNT != 0 {
                continue;
            }
            let (x, y) = (i as i16 % COLS, i as i16 / COLS);
            let cells = &mut self.cells;
            let stack = &mut self.stack;
            let opened = &mut self.opened;
            around(x, y, |j| {
                // A blank's neighbours are never mines.
                if cells[j] & (OPEN | FLAG) == 0 {
                    cells[j] |= OPEN;
                    *opened += 1;
                    stack[top] = j as u8;
                    top += 1;
                }
            });
        }
        true
    }

    fn press(&mut self) {
        let i = idx(self.cx, self.cy);
        if !self.placed {
            self.place(self.cx, self.cy);
        }
        let mut safe = true;
        if self.cells[i] & OPEN != 0 {
            // Chord: open the neighbours once enough flags are around.
            let need = self.cells[i] & COUNT;
            let mut flags = 0;
            let cells = &self.cells;
            around(self.cx, self.cy, |j| flags += (cells[j] & FLAG != 0) as u8);
            if need > 0 && flags == need {
                let mut list = [0u8; 8];
                let mut n = 0;
                around(self.cx, self.cy, |j| {
                    list[n] = j as u8;
                    n += 1;
                });
                for &j in &list[..n] {
                    safe &= self.open(j as usize);
                }
            }
        } else {
            safe = self.open(i);
        }
        if !safe {
            self.set_phase(Phase::Lost);
        } else if self.opened as usize == CELLS - MINES as usize {
            for c in self.cells.iter_mut() {
                if *c & MINE != 0 {
                    *c |= FLAG;
                }
            }
            self.flags = MINES;
            let secs = (self.time / 10_000).max(1);
            if !self.have_best || secs < self.best {
                self.best = secs;
                self.have_best = true;
                self.new_best = true;
                scores::save(api(), PKG, ID, secs);
            }
            self.set_phase(Phase::Won);
        }
    }

    fn flag(&mut self) {
        let i = idx(self.cx, self.cy);
        if self.cells[i] & OPEN != 0 {
            return;
        }
        self.cells[i] ^= FLAG;
        if self.cells[i] & FLAG != 0 {
            self.flags += 1;
        } else {
            self.flags -= 1;
        }
        self.hud = true;
    }

    fn look(&self, i: usize) -> u8 {
        let c = self.cells[i];
        let v = if c & OPEN != 0 {
            c & COUNT
        } else if self.phase == Phase::Lost && c & MINE != 0 {
            if i == self.blown as usize { BLOWN } else if c & FLAG != 0 { FLAGGED } else { SHOW_MINE }
        } else if c & FLAG != 0 {
            if self.phase == Phase::Lost { WRONG_FLAG } else { FLAGGED }
        } else {
            HIDDEN
        };
        let here = i == idx(self.cx, self.cy) && matches!(self.phase, Phase::Playing | Phase::Ready);
        v | if here { CURSOR } else { 0 }
    }

    fn draw_cell(&self, api: &Api, i: usize, v: u8) {
        let p = pal();
        let x = LEFT + (i as i16 % COLS) * PITCH;
        let y = TOP + (i as i16 / COLS) * PITCH;
        let kind = v & !CURSOR;
        let fill = match kind {
            HIDDEN | FLAGGED | WRONG_FLAG => p.card_hi,
            BLOWN => p.alert,
            _ => p.card,
        };
        (api.fill_rect)(x - 1, y - 1, 10, 10, if v & CURSOR != 0 { p.accent } else { p.bg });
        (api.fill_rect)(x, y, 8, 8, fill);
        match kind {
            1..=8 => {
                let c = match kind {
                    1 => p.accent,
                    2 => p.ok,
                    3 => p.alert,
                    4 => p.warn,
                    _ => p.text,
                };
                let d = [b'0' + kind];
                text(api, x + 2, y, &d, c, fill, F5);
            }
            FLAGGED | WRONG_FLAG => {
                (api.fill_rect)(x + 2, y + 1, 3, 3, p.alert);
                (api.fill_rect)(x + 5, y + 1, 1, 6, p.text);
                (api.fill_rect)(x + 3, y + 6, 4, 1, p.text);
                if kind == WRONG_FLAG {
                    (api.draw_line)(x, y, x + 7, y + 7, p.warn);
                    (api.draw_line)(x + 7, y, x, y + 7, p.warn);
                }
            }
            SHOW_MINE | BLOWN => {
                (api.draw_circle)(x + 4, y + 4, 2, p.text, true);
                (api.fill_rect)(x + 1, y + 4, 7, 1, p.text);
                (api.fill_rect)(x + 4, y + 1, 1, 7, p.text);
            }
            _ => {}
        }
    }

    fn draw(&mut self, api: &Api) {
        let p = pal();
        if self.full {
            (api.fill_rect)(0, BAR, W as u16, (H - BAR) as u16, p.bg);
            self.painted.fill(UNPAINTED);
            self.hud = true;
        }
        let secs = self.time / 10_000;
        if secs != self.shown_secs {
            self.shown_secs = secs;
            self.hud = true;
        }
        if self.hud {
            self.hud = false;
            match self.phase {
                Phase::Won => {
                    bar(api, b"CLEARED!");
                    if self.new_best {
                        text(api, 58, 3, b"NEW BEST", p.ok, p.card, F5);
                    }
                    bar_value(api, b"TIME", secs.max(1), 50);
                }
                Phase::Lost => {
                    (api.fill_rect)(0, 0, W as u16, BAR as u16, p.card);
                    text(api, 4, 2, b"BOOM!", p.alert, p.card, F6);
                    text(api, 48, 3, b"5 NEW GAME", p.dim, p.card, F5);
                    bar_value(api, b"", secs, 30);
                }
                _ => {
                    bar(api, b"MINES");
                    let left = MINES as i32 - self.flags as i32;
                    let n = Num::new(api, left.max(0) as u32);
                    text(api, 46, 3, b"LEFT", p.dim, p.card, F5);
                    text(api, 68, 2, n.as_bytes(), p.text, p.card, F6);
                    bar_value(api, b"TIME", secs, 70);
                }
            }
        }
        // Cursor cell last, so its frame is not cut by a neighbour's.
        let cur = idx(self.cx, self.cy);
        for pass in 0..2 {
            for i in 0..CELLS {
                if (i == cur) != (pass == 1) {
                    continue;
                }
                let v = self.look(i);
                if v != self.painted[i] {
                    self.painted[i] = v;
                    self.draw_cell(api, i, v);
                }
            }
        }
        if self.full {
            self.full = false;
            let best = Line::new().s(b"BEST ").n(api, self.best).s(b"S");
            match self.phase {
                Phase::Ready => panel(
                    api,
                    &[
                        (b"MINESWEEPER", p.accent),
                        (b"2 4 6 8 MOVE", p.text),
                        (b"5 OPEN  0 FLAG", p.text),
                        (b"5 START", p.text),
                        if self.have_best { (best.as_bytes(), p.dim) } else { (b"30 MINES", p.dim) },
                    ],
                ),
                Phase::Paused => panel(
                    api,
                    &[(b"PAUSED", p.accent), (b"5 RESUME", p.text), (b"EXIT QUIT", p.dim)],
                ),
                _ => {}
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
        AppEvent::Key { id, kind: kind @ (PRESS | REPEAT) } => match (g.phase, id) {
            (Phase::Playing, KEY_MENU) if kind == PRESS => g.set_phase(Phase::Paused),
            (Phase::Playing, 5) if kind == PRESS => g.press(),
            (Phase::Playing, 0 | KEY_POUND | KEY_STAR) if kind == PRESS => g.flag(),
            (Phase::Playing, _) => {
                if let Some(d) = Dir::of_key(id) {
                    g.cx = (g.cx + d.dx() + COLS) % COLS;
                    g.cy = (g.cy + d.dy() + ROWS) % ROWS;
                }
            }
            (Phase::Ready | Phase::Paused, 5 | KEY_MENU) if kind == PRESS => g.set_phase(Phase::Playing),
            (Phase::Won | Phase::Lost, 5 | KEY_MENU) if kind == PRESS => {
                g.rng.seed(api);
                g.reset();
                g.set_phase(Phase::Playing);
            }
            _ => {}
        },
        AppEvent::Tick { dt_100us } => {
            if g.phase == Phase::Playing && g.placed {
                g.time = g.time.saturating_add(dt_100us);
            }
        }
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
