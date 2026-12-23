//! INVADERS: shoot the ranks before they land. The ship fires on its own whenever its last
//! shot is gone, because the keypad only reports one key at a time. Hold 4 or 6 to move.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../../shell.rs"]
mod shell;
use shell::{Game, Phase, Shell, TALL};

const COLS: usize = if TALL { 6 } else { 8 };
const ROWS: usize = 4;
const CELL_W: i16 = 15;
const CELL_H: i16 = 11;
/// Drawn with two blank pixels each side, which rub out the old picture as it moves.
const SPRITE_W: i16 = 12;
const SPRITE_H: i16 = 7;
const MOVE: i16 = 2;
const DROP: i16 = 5;
const SHIP_W: i16 = 11;
const SHIP_Y: i16 = H - 8;
const BUNKERS: usize = 3;
const BUNKER_Y: i16 = SHIP_Y - 14;
const BUNKER_W: i16 = 16;
const BOMBS: usize = 3;
const NONE: i16 = -1;
const STEP: u32 = 100;

static SPRITES: [[u8; 7]; 3] = [
    [0x18, 0x3C, 0x7E, 0xDB, 0xFF, 0x5A, 0xA5],
    [0x42, 0x24, 0x7E, 0xDB, 0xFF, 0xBD, 0x24],
    [0x3C, 0x7E, 0xDB, 0xFF, 0x66, 0x5A, 0xC3],
];

struct Invaders {
    alive: [u8; ROWS],
    gx: i16,
    gy: i16,
    right: bool,
    wait: u32,
    ship: i16,
    shot: (i16, i16),
    bombs: [(i16, i16); BOMBS],
    bomb_wait: u32,
    bunkers: [[u8; 4]; BUNKERS],
    lives: u8,
    wave: u8,
    score: u32,
    acc: u32,
    /// Time left of the pause after the ship was hit.
    stunned: u32,
    hud: bool,
    ranks: bool,
    clear: bool,
    walls: bool,
    drawn_ship: i16,
    drawn_shot: (i16, i16),
    drawn_bombs: [(i16, i16); BOMBS],
}

static mut SHELL: Shell = Shell::new();
static mut GAME: Invaders = Invaders {
    alive: [0; ROWS],
    gx: 0,
    gy: 0,
    right: true,
    wait: 0,
    ship: 0,
    shot: (0, NONE),
    bombs: [(0, NONE); BOMBS],
    bomb_wait: 0,
    bunkers: [[0; 4]; BUNKERS],
    lives: 0,
    wave: 0,
    score: 0,
    acc: 0,
    stunned: 0,
    hud: true,
    ranks: true,
    clear: false,
    walls: true,
    drawn_ship: 0,
    drawn_shot: (0, NONE),
    drawn_bombs: [(0, NONE); BOMBS],
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    unsafe { shell::run(&mut *core::ptr::addr_of_mut!(GAME), &mut *core::ptr::addr_of_mut!(SHELL), api, ev) }
}

const fn bunker_x(i: usize) -> i16 {
    let gap = (W - BUNKERS as i16 * BUNKER_W) / (BUNKERS as i16 + 1);
    gap + i as i16 * (BUNKER_W + gap)
}

impl Invaders {
    fn new_wave(&mut self) {
        self.alive = [((1u16 << COLS) - 1) as u8; ROWS];
        self.gx = 4;
        self.gy = BAR + 4 + 4 * self.wave.min(5) as i16;
        self.right = true;
        self.wait = 0;
        self.bunkers = [[0x7E, 0xFF, 0xFF, 0xC3]; BUNKERS];
        self.quiet();
        self.clear = true;
        self.walls = true;
    }

    fn quiet(&mut self) {
        self.shot.1 = NONE;
        self.bombs = [(0, NONE); BOMBS];
        self.bomb_wait = 6_000;
    }

    fn count(&self) -> u32 {
        self.alive.iter().map(|r| r.count_ones()).sum()
    }

    fn columns(&self) -> u8 {
        self.alive.iter().fold(0, |a, r| a | r)
    }

    /// Chips a bunker at this point. True if there was something to hit.
    fn chip(&mut self, x: i16, y: i16) -> bool {
        for i in 0..BUNKERS {
            let (cx, cy) = ((x - bunker_x(i)).div_euclid(2), (y - BUNKER_Y).div_euclid(2));
            if (0..8).contains(&cx) && (0..4).contains(&cy) && self.bunkers[i][cy as usize] & 0x80 >> cx != 0 {
                let hole = (0x1C0u16 >> cx) as u8;
                self.bunkers[i][cy as usize] &= !hole;
                self.walls = true;
                return true;
            }
        }
        false
    }

    fn march(&mut self, api: &Api, sh: &mut Shell) {
        let columns = self.columns();
        let first = self.gx + columns.trailing_zeros() as i16 * CELL_W;
        let last = self.gx + (7 - columns.leading_zeros() as i16) * CELL_W + SPRITE_W;
        if if self.right { last + MOVE > W } else { first - MOVE < 0 } {
            self.right = !self.right;
            self.gy += DROP;
            self.clear = true;
            let lowest = (0..ROWS).rev().find(|&r| self.alive[r] != 0).unwrap_or(0) as i16;
            let foot = self.gy + lowest * CELL_H + SPRITE_H;
            if foot > BUNKER_Y {
                self.bunkers = [[0; 4]; BUNKERS];
                self.walls = true;
            }
            if foot > SHIP_Y {
                self.lives = 0;
                self.hud = true;
                sh.end::<Self>(api, false, b"THEY LANDED", Some(self.score), 800);
            }
        } else {
            self.gx += if self.right { MOVE } else { -MOVE };
        }
        self.ranks = true;
    }

    fn drop_bomb(&mut self, sh: &mut Shell) {
        let col = sh.rng.below(COLS as u32) as usize;
        let Some(row) = (0..ROWS).rev().find(|&r| self.alive[r] & 1 << col != 0) else { return };
        if let Some(bomb) = self.bombs.iter_mut().find(|b| b.1 == NONE) {
            *bomb = (self.gx + col as i16 * CELL_W + 5, self.gy + row as i16 * CELL_H + SPRITE_H + 1);
        }
    }

    fn step(&mut self, api: &Api, sh: &mut Shell) {
        if self.stunned > 0 {
            self.stunned = self.stunned.saturating_sub(STEP);
            self.hud |= self.stunned == 0;
            return;
        }
        if sh.held.has(4) || sh.held.has(KEY_STAR) {
            self.ship = (self.ship - 1).max(0);
        }
        if sh.held.has(6) || sh.held.has(KEY_POUND) {
            self.ship = (self.ship + 1).min(W - SHIP_W);
        }
        // The shot, three pixels at a time.
        if self.shot.1 == NONE {
            self.shot = (self.ship + SHIP_W / 2, SHIP_Y - 5);
        } else {
            self.shot.1 -= 3;
            let (x, y) = self.shot;
            let (col, row) = ((x - self.gx).div_euclid(CELL_W), (y - self.gy).div_euclid(CELL_H));
            if y < BAR || self.chip(x, y) {
                self.shot.1 = NONE;
            } else if (0..COLS as i16).contains(&col)
                && (0..ROWS as i16).contains(&row)
                && (1..SPRITE_W).contains(&(x - self.gx - col * CELL_W))
                && y - self.gy - row * CELL_H < SPRITE_H
                && self.alive[row as usize] & 1 << col != 0
            {
                self.alive[row as usize] &= !(1 << col);
                self.shot.1 = NONE;
                self.score += 10 * (ROWS as u32 - row as u32);
                self.hud = true;
                self.ranks = true;
                if self.count() == 0 {
                    self.wave += 1;
                    self.score += 100;
                    self.new_wave();
                    return;
                }
            }
        }
        // The bombs, which speed up with the waves.
        self.bomb_wait = self.bomb_wait.saturating_sub(STEP);
        if self.bomb_wait == 0 {
            self.bomb_wait = 4_000 + sh.rng.below(8_000);
            self.drop_bomb(sh);
        }
        let fall = 1 + (self.wave >= 3) as i16;
        for i in 0..BOMBS {
            let (x, y) = self.bombs[i];
            if y == NONE {
                continue;
            }
            let y = y + fall;
            self.bombs[i].1 = if y > H - 5 || self.chip(x, y + 4) { NONE } else { y };
            if y + 4 >= SHIP_Y && x + 1 >= self.ship && x < self.ship + SHIP_W {
                self.lives -= 1;
                self.hud = true;
                self.quiet();
                if self.lives == 0 {
                    sh.end::<Self>(api, false, b"GAME OVER", Some(self.score), 800);
                } else {
                    self.stunned = 10_000;
                }
                return;
            }
        }
        // Fewer of them march faster.
        self.wait += STEP;
        if self.wait >= 600 + self.count() * 180 {
            self.wait = 0;
            self.march(api, sh);
        }
    }

    fn draw_ranks(&mut self, api: &Api) {
        let p = pal();
        let colors = [p.alert, p.accent, p.ok, p.ok];
        for row in 0..ROWS {
            let sprite = &SPRITES[row.min(2)];
            for col in 0..COLS {
                let on = self.alive[row] & 1 << col != 0;
                let mut px = [p.bg; (SPRITE_W * SPRITE_H) as usize];
                if on {
                    for (y, bits) in sprite.iter().enumerate() {
                        for x in 0..8 {
                            if bits & 0x80 >> x != 0 {
                                px[y * SPRITE_W as usize + x + 2] = colors[row];
                            }
                        }
                    }
                }
                let (x, y) = (self.gx + col as i16 * CELL_W, self.gy + row as i16 * CELL_H);
                // A gap in the ranks can hang over the edge of the screen.
                if on || (x >= 0 && x + SPRITE_W <= W && y + SPRITE_H < BUNKER_Y) {
                    (api.blit)(x, y, SPRITE_W as u16, SPRITE_H as u16, px.as_ptr());
                }
            }
        }
    }
}

fn dash(api: &Api, old: &mut (i16, i16), new: (i16, i16), color: u16, full: bool) {
    if *old != new || full {
        if old.1 != NONE {
            (api.fill_rect)(old.0, old.1, 1, 5, pal().bg);
        }
        if new.1 != NONE {
            (api.fill_rect)(new.0, new.1, 1, 5, color);
        }
        *old = new;
    }
}

impl Game for Invaders {
    const PKG: &'static [u8] = b"ARCADE 2";
    const ID: u8 = 2;
    const TITLE: &'static [u8] = b"INVADERS";
    const HELP: [&'static [u8]; 2] = [b"4 6 MOVE", b"FIRES ITSELF"];

    fn start(&mut self, _: &mut Shell) {
        self.lives = 3;
        self.wave = 0;
        self.score = 0;
        self.acc = 0;
        self.stunned = 0;
        self.ship = (W - SHIP_W) / 2;
        self.new_wave();
    }

    fn key(&mut self, _: &Api, _: &mut Shell, _: u8, _: u8) {}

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
        if self.clear && !full {
            (api.fill_rect)(0, BAR, W as u16, (SHIP_Y - BAR) as u16, p.bg);
        }
        let fresh = full || self.clear;
        self.clear = false;
        if fresh || self.ranks {
            self.ranks = false;
            self.draw_ranks(api);
        }
        if fresh || self.walls {
            self.walls = false;
            for (i, rows) in self.bunkers.iter().enumerate() {
                for (y, bits) in rows.iter().enumerate() {
                    for x in 0..8 {
                        let color = if bits & 0x80 >> x != 0 { p.warn } else { p.bg };
                        let at = (bunker_x(i) + x * 2, BUNKER_Y + y as i16 * 2);
                        if color != p.bg || !fresh {
                            (api.fill_rect)(at.0, at.1, 2, 2, color);
                        }
                    }
                }
            }
        }
        dash(api, &mut self.drawn_shot, self.shot, p.text, fresh);
        for i in 0..BOMBS {
            dash(api, &mut self.drawn_bombs[i], self.bombs[i], p.alert, fresh);
        }
        if fresh || self.hud || self.ship != self.drawn_ship {
            let color = if self.stunned > 0 || self.lives == 0 { p.alert } else { p.accent };
            (api.fill_rect)(self.drawn_ship, SHIP_Y, SHIP_W as u16, 6, p.bg);
            (api.fill_rect)(self.ship + 4, SHIP_Y, 3, 2, color);
            (api.fill_rect)(self.ship, SHIP_Y + 2, SHIP_W as u16, 4, color);
            self.drawn_ship = self.ship;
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
