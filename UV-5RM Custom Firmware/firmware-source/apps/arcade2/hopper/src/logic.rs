//! ROAD HOPPER: get across the road, then over the river on the logs. 2 4 6 8 hop. Every
//! fourth crossing makes the traffic faster.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../../shell.rs"]
mod shell;
use shell::{Game, Phase, Shell, TALL};

const LANE_H: i16 = 14;
const ROWS: usize = if TALL { 10 } else { 8 };
/// Rows from the top: home, river, a bank, road, and the start.
const RIVER_END: usize = if TALL { 4 } else { 3 };
const BANK: usize = RIVER_END + 1;
const START: usize = ROWS - 1;
const HOPPER: i16 = 10;
const HOP: i16 = 16;
const ONE: i32 = 16;
const STEP: u32 = 100;

const WATER: u16 = 0x1A0F;
const LOG: u16 = 0xAC8A;
const GRASS: u16 = 0x2C46;

#[derive(Clone, Copy)]
struct Lane {
    /// Sixteenths of a pixel per step; the sign is the direction.
    speed: i32,
    /// Pixels from one car or log to the next, and how long each one is.
    gap: i32,
    len: i32,
}

const NO: Lane = Lane { speed: 0, gap: 1, len: 0 };
static LANES: [Lane; ROWS] = {
    let mut lanes = [NO; ROWS];
    lanes[1] = Lane { speed: 8, gap: 74, len: 44 };
    lanes[2] = Lane { speed: -6, gap: 62, len: 34 };
    lanes[3] = Lane { speed: 10, gap: 84, len: 52 };
    if TALL {
        lanes[4] = Lane { speed: -8, gap: 70, len: 40 };
    }
    lanes[BANK + 1] = Lane { speed: -13, gap: 88, len: 18 };
    lanes[BANK + 2] = Lane { speed: 7, gap: 64, len: 24 };
    if TALL {
        lanes[BANK + 3] = Lane { speed: -9, gap: 72, len: 16 };
    } else {
        lanes[BANK + 1] = Lane { speed: -10, gap: 80, len: 18 };
    }
    lanes
};

struct Hopper {
    /// How far each lane has moved, in sixteenths of a pixel.
    at: [i32; ROWS],
    drawn_at: [i32; ROWS],
    x: i32,
    row: usize,
    best_row: usize,
    crossings: u8,
    lives: u8,
    score: u32,
    acc: u32,
    stunned: u32,
    hud: bool,
    drawn: (i16, usize, bool),
}

static mut SHELL: Shell = Shell::new();
static mut GAME: Hopper = Hopper {
    at: [0; ROWS],
    drawn_at: [0; ROWS],
    x: 0,
    row: START,
    best_row: START,
    crossings: 0,
    lives: 0,
    score: 0,
    acc: 0,
    stunned: 0,
    hud: true,
    drawn: (0, START, false),
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    unsafe { shell::run(&mut *core::ptr::addr_of_mut!(GAME), &mut *core::ptr::addr_of_mut!(SHELL), api, ev) }
}

/// Whether a car or log covers pixel column `x` of a lane.
fn covered(row: usize, at: i32, x: i16) -> bool {
    let lane = &LANES[row];
    (x as i32 - at.div_euclid(ONE)).rem_euclid(lane.gap) < lane.len
}

fn is_river(row: usize) -> bool {
    (1..=RIVER_END).contains(&row)
}

/// Paints columns `from..to` of a lane, one run of the same thing at a time.
fn paint(api: &Api, row: usize, at: i32, from: i16, to: i16) {
    let p = pal();
    let y = BAR + row as i16 * LANE_H;
    let base = if is_river(row) {
        WATER
    } else if row == 0 || row == BANK || row == START {
        GRASS
    } else {
        p.card
    };
    let (body, stripe) = if is_river(row) {
        (LOG, 0x8B47)
    } else {
        ([p.alert, p.accent, p.warn][row % 3], p.bg)
    };
    let mut x = from;
    while x < to {
        let on = covered(row, at, x);
        let start = x;
        while x < to && covered(row, at, x) == on {
            x += 1;
        }
        let w = (x - start) as u16;
        (api.fill_rect)(start, y, w, LANE_H as u16, base);
        if on {
            (api.fill_rect)(start, y + 2, w, LANE_H as u16 - 4, body);
            (api.fill_rect)(start, y + 6, w, 2, stripe);
        }
    }
}

impl Hopper {
    fn home(&mut self) {
        self.row = START;
        self.best_row = START;
        self.x = ((W - HOPPER) / 2) as i32 * ONE;
    }

    fn die(&mut self, api: &Api, sh: &mut Shell) {
        self.lives -= 1;
        self.hud = true;
        self.stunned = 7_000;
        if self.lives == 0 {
            sh.end::<Self>(api, false, b"GAME OVER", Some(self.score), 800);
        }
    }

    fn step(&mut self, api: &Api, sh: &mut Shell) {
        if self.stunned > 0 {
            self.stunned = self.stunned.saturating_sub(STEP);
            if self.stunned == 0 {
                self.home();
            }
            return;
        }
        let pace = 10 + 2 * (self.crossings / 4).min(6) as i32;
        for (row, at) in self.at.iter_mut().enumerate() {
            let lane = &LANES[row];
            let moved = lane.speed * pace / 10;
            *at = (*at + moved).rem_euclid(lane.gap * ONE);
            if is_river(row) && row == self.row {
                self.x += moved;
            }
        }
        let x = (self.x / ONE) as i16;
        if self.x < 0 || x + HOPPER > W {
            self.x = self.x.clamp(0, (W - HOPPER) as i32 * ONE);
            self.die(api, sh);
        } else if is_river(self.row) {
            if !covered(self.row, self.at[self.row], x + HOPPER / 2) {
                self.die(api, sh);
            }
        } else if (x + 1..x + HOPPER - 1).any(|x| covered(self.row, self.at[self.row], x)) {
            self.die(api, sh);
        }
    }

    fn hop(&mut self, dir: Dir) {
        let row = self.row as i16 + dir.dy();
        if row > START as i16 {
            return;
        }
        self.row = row as usize;
        self.x = (self.x + (dir.dx() * HOP) as i32 * ONE).clamp(0, (W - HOPPER) as i32 * ONE);
        if self.row < self.best_row {
            self.best_row = self.row;
            self.score += 10;
            self.hud = true;
        }
        if self.row == 0 {
            self.score += 50;
            self.crossings = self.crossings.saturating_add(1);
            self.home();
        }
    }
}

impl Game for Hopper {
    const PKG: &'static [u8] = b"ARCADE 2";
    const ID: u8 = 3;
    const TITLE: &'static [u8] = b"HOPPER";
    const HELP: [&'static [u8]; 2] = [b"2 4 6 8 HOP", b"RIDE THE LOGS"];

    fn start(&mut self, _: &mut Shell) {
        self.lives = 3;
        self.score = 0;
        self.crossings = 0;
        self.acc = 0;
        self.stunned = 0;
        self.home();
    }

    fn key(&mut self, _: &Api, _: &mut Shell, id: u8, kind: u8) {
        if kind == PRESS && self.stunned == 0 {
            if let Some(dir) = Dir::of_key(id) {
                self.hop(dir);
            }
        }
    }

    fn tick(&mut self, api: &Api, sh: &mut Shell, dt: u32) {
        self.acc = (self.acc + dt).min(5 * STEP);
        while self.acc >= STEP && sh.phase == Phase::Playing {
            self.acc -= STEP;
            self.step(api, sh);
        }
    }

    fn partial(&self) -> Option<u32> {
        Some(self.score)
    }

    fn draw(&mut self, api: &Api, _: &Shell, full: bool) {
        let p = pal();
        let now = ((self.x / ONE) as i16, self.row, self.stunned > 0);
        let mut redraw = full || now != self.drawn;
        for row in 0..ROWS {
            let (old, new) = (self.drawn_at[row], self.at[row]);
            if full {
                paint(api, row, new, 0, W);
            } else if old != new {
                // Only the columns that changed: the ends of each car and log.
                let mut x = 0;
                while x < W {
                    if covered(row, old, x) == covered(row, new, x) {
                        x += 1;
                        continue;
                    }
                    let start = x;
                    while x < W && covered(row, old, x) != covered(row, new, x) {
                        x += 1;
                    }
                    paint(api, row, new, start, x);
                }
                redraw |= row == self.row;
            }
            self.drawn_at[row] = new;
        }
        if redraw {
            let (x, row, _) = self.drawn;
            if !full && (x, row) != (now.0, now.1) {
                paint(api, row, self.at[row], x, x + HOPPER);
            }
            let y = BAR + now.1 as i16 * LANE_H + 2;
            let color = if now.2 { p.alert } else { p.ok };
            (api.fill_rect)(now.0, y + 1, HOPPER as u16, 8, color);
            (api.fill_rect)(now.0 + 2, y, 2, 3, p.text);
            (api.fill_rect)(now.0 + 6, y, 2, 3, p.text);
            (api.fill_rect)(now.0 + 3, y + 5, 4, 2, p.bg);
            self.drawn = now;
        }
        if full || self.hud {
            self.hud = false;
            bar_value(api, b"", self.score, 44);
            for i in 0..3 {
                let color = if i < self.lives as i16 { p.ok } else { p.card };
                (api.fill_rect)(58 + i * 7, 5, 5, 4, color);
            }
        }
    }
}
