//! BREAKOUT: keep the ball up and clear the bricks. Higher rows are worth more, and each
//! cleared wall makes the ball faster. Hold 4 or 6 to move, 5 to launch.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../../shell.rs"]
mod shell;
use shell::{Game, Shell, TALL};

const BRICK_W: i16 = 16;
const BRICK_H: i16 = 7;
const COLS: usize = (W / BRICK_W) as usize;
const ROWS: usize = if TALL { 6 } else { 5 };
const TOP: i16 = BAR + 8;
/// Its own colors: a theme's can be too much alike to tell the rows apart.
const COLORS: [u16; 6] = [0xE9A6, 0xFC60, 0xFEC5, 0x4E09, 0x2D9C, 0x7BDF];
const PADDLE_W: i16 = 30;
const PADDLE_Y: i16 = H - 8;
const BALL: i16 = 4;
/// Positions and speeds are in sixteenths of a pixel, and a step is 10 ms.
const ONE: i16 = 16;
const STEP: u32 = 100;

struct Breakout {
    bricks: [u16; ROWS],
    dirty: [u16; ROWS],
    paddle: i16,
    x: i16,
    y: i16,
    vx: i16,
    vy: i16,
    stuck: bool,
    lives: u8,
    level: u8,
    score: u32,
    acc: u32,
    hud: bool,
    drawn_paddle: i16,
    drawn_ball: (i16, i16),
}

static mut SHELL: Shell = Shell::new();
static mut GAME: Breakout = Breakout {
    bricks: [0; ROWS],
    dirty: [0; ROWS],
    paddle: 0,
    x: 0,
    y: 0,
    vx: 0,
    vy: 0,
    stuck: true,
    lives: 0,
    level: 0,
    score: 0,
    acc: 0,
    hud: true,
    drawn_paddle: 0,
    drawn_ball: (0, 0),
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    unsafe { shell::run(&mut *core::ptr::addr_of_mut!(GAME), &mut *core::ptr::addr_of_mut!(SHELL), api, ev) }
}

impl Breakout {
    fn wall(&mut self) {
        self.bricks = [(1 << COLS) - 1; ROWS];
        self.dirty = self.bricks;
        self.stick();
    }

    fn stick(&mut self) {
        self.stuck = true;
        self.vy = -(20 + 3 * self.level.min(7) as i16);
        self.vx = 8;
    }

    /// Takes the brick at this point, if there is one.
    fn hit(&mut self, x: i16, y: i16) -> bool {
        let row = (y - TOP).div_euclid(BRICK_H);
        let col = x / BRICK_W;
        if row < 0 || row >= ROWS as i16 || col >= COLS as i16 {
            return false;
        }
        let bit = 1 << col;
        let row = row as usize;
        if self.bricks[row] & bit == 0 {
            return false;
        }
        self.bricks[row] &= !bit;
        self.dirty[row] |= bit;
        self.score += 10 * (ROWS - row) as u32;
        self.hud = true;
        true
    }

    fn step(&mut self, api: &Api, sh: &mut Shell) {
        if sh.held.has(4) || sh.held.has(KEY_STAR) {
            self.paddle = (self.paddle - 2).max(0);
        }
        if sh.held.has(6) || sh.held.has(KEY_POUND) {
            self.paddle = (self.paddle + 2).min(W - PADDLE_W);
        }
        if self.stuck {
            self.x = (self.paddle + (PADDLE_W - BALL) / 2) * ONE;
            self.y = (PADDLE_Y - BALL) * ONE;
            return;
        }
        // One axis at a time, so it's clear which side of a brick was hit.
        let y = self.y / ONE;
        let nx = self.x + self.vx;
        let edge = nx.div_euclid(ONE) + if self.vx > 0 { BALL - 1 } else { 0 };
        if edge < 0 || edge >= W || self.hit(edge, y) || self.hit(edge, y + BALL - 1) {
            self.vx = -self.vx;
        } else {
            self.x = nx;
        }
        let x = self.x / ONE;
        let ny = self.y + self.vy;
        let edge = ny.div_euclid(ONE) + if self.vy > 0 { BALL - 1 } else { 0 };
        if edge < BAR || self.hit(x, edge) || self.hit(x + BALL - 1, edge) {
            self.vy = -self.vy;
        } else if self.vy > 0 && edge >= PADDLE_Y && x + BALL > self.paddle && x < self.paddle + PADDLE_W {
            // Where it lands on the paddle decides the angle.
            self.vy = -self.vy;
            self.vx = (x + BALL / 2 - self.paddle - PADDLE_W / 2) * 2;
        } else if edge >= H {
            self.lives -= 1;
            self.hud = true;
            if self.lives == 0 {
                self.y = (H - BALL) * ONE;
                sh.end::<Self>(api, false, b"GAME OVER", Some(self.score), 600);
            } else {
                self.stick();
            }
            return;
        } else {
            self.y = ny;
        }
        if self.bricks == [0; ROWS] {
            self.level += 1;
            self.score += 100;
            self.wall();
        }
    }
}

impl Game for Breakout {
    const PKG: &'static [u8] = b"ARCADE 2";
    const ID: u8 = 1;
    const TITLE: &'static [u8] = b"BREAKOUT";
    const HELP: [&'static [u8]; 2] = [b"4 6 MOVE", b"5 LAUNCH"];

    fn start(&mut self, _: &mut Shell) {
        self.lives = 3;
        self.level = 0;
        self.score = 0;
        self.acc = 0;
        self.paddle = (W - PADDLE_W) / 2;
        self.wall();
        self.x = (self.paddle + (PADDLE_W - BALL) / 2) * ONE;
        self.y = (PADDLE_Y - BALL) * ONE;
    }

    fn key(&mut self, _: &Api, _: &mut Shell, id: u8, kind: u8) {
        if kind == PRESS && matches!(id, 5 | 2 | KEY_UP) {
            self.stuck = false;
        }
    }

    fn tick(&mut self, api: &Api, sh: &mut Shell, dt: u32) {
        self.acc = (self.acc + dt).min(5 * STEP);
        while self.acc >= STEP && sh.phase == shell::Phase::Playing {
            self.acc -= STEP;
            self.step(api, sh);
        }
    }

    fn partial(&self) -> Option<u32> {
        Some(self.score)
    }

    fn draw(&mut self, api: &Api, _: &Shell, full: bool) {
        let p = pal();
        if full {
            self.dirty = self.bricks;
            self.hud = true;
        }
        let ball = (self.x / ONE, self.y / ONE);
        if full || ball != self.drawn_ball {
            (api.fill_rect)(self.drawn_ball.0, self.drawn_ball.1, BALL as u16, BALL as u16, p.bg);
        }
        for row in 0..ROWS {
            for col in 0..COLS {
                if self.dirty[row] & 1 << col != 0 {
                    let color = if self.bricks[row] & 1 << col != 0 { COLORS[row] } else { p.bg };
                    let (x, y) = (col as i16 * BRICK_W, TOP + row as i16 * BRICK_H);
                    (api.fill_rect)(x, y, BRICK_W as u16 - 1, BRICK_H as u16 - 1, color);
                }
            }
            self.dirty[row] = 0;
        }
        if full || self.paddle != self.drawn_paddle {
            (api.fill_rect)(self.drawn_paddle, PADDLE_Y, PADDLE_W as u16, 4, p.bg);
            (api.fill_rect)(self.paddle, PADDLE_Y, PADDLE_W as u16, 4, p.accent);
            self.drawn_paddle = self.paddle;
        }
        if full || ball != self.drawn_ball {
            (api.fill_rect)(ball.0, ball.1, BALL as u16, BALL as u16, p.text);
            self.drawn_ball = ball;
        }
        if self.hud {
            self.hud = false;
            bar_value(api, b"", self.score, 44);
            for i in 0..3 {
                let color = if i < self.lives as i16 { p.ok } else { p.card };
                (api.fill_rect)(58 + i * 7, 5, 5, 4, color);
            }
        }
    }
}
