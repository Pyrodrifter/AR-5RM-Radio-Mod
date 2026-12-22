//! RAPID ROLL: platforms rise toward a spiked ceiling; keep the ball alive by
//! rolling it onto them. Red spiked platforms kill, hearts give an extra life.
//! The climb gets faster the longer you last.
//!
//! 4 and 6 roll, 5 starts, MENU pauses, EXIT goes back.
#![no_std]
#![no_main]

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const PKG: &[u8] = b"ARCADE";
const ID: u8 = 3;

/// One game step, in 100 us units.
const STEP: u32 = 200;
/// Fixed point: positions are in 1/16 px.
const FP: i32 = 16;
/// Ball radius.
const R: i16 = 3;
const PW: i16 = 30;
const PH: i16 = 4;
const SPIKES: i16 = BAR + 6;
const NP: usize = 8;
const MAX_LIVES: u8 = 5;
const NO_PLAT: u8 = 0xFF;

const EMPTY: u8 = 0;
const SOLID: u8 = 1;
const SPIKED: u8 = 2;

#[derive(Clone, Copy)]
struct Plat {
    x: i16,
    y: i32,
    kind: u8,
    heart: bool,
    /// What is on screen: top row, whether drawn, whether its heart is.
    dy: i16,
    drawn: bool,
    dheart: bool,
}

const NO_PLATFORM: Plat = Plat { x: 0, y: 0, kind: EMPTY, heart: false, dy: 0, drawn: false, dheart: false };

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ready,
    Playing,
    /// Frozen for a moment after losing a life, ball blinking.
    Respawn,
    Paused,
    Over,
}

struct Game {
    plats: [Plat; NP],
    bx: i16,
    by: i32,
    vy: i32,
    on: u8,
    lives: u8,
    phase: Phase,
    wait: u16,
    acc: u32,
    steps: u32,
    score: u32,
    best: u32,
    have_best: bool,
    new_best: bool,
    gap: i32,
    /// Ball as drawn: centre, or not drawn.
    dbx: i16,
    dby: i16,
    ball_drawn: bool,
    held: Held,
    rng: Rng,
    full: bool,
    hud: bool,
}

static mut GAME: Game = Game {
    plats: [NO_PLATFORM; NP],
    bx: 0,
    by: 0,
    vy: 0,
    on: 0,
    lives: 0,
    phase: Phase::Ready,
    wait: 0,
    acc: 0,
    steps: 0,
    score: 0,
    best: 0,
    have_best: false,
    new_best: false,
    gap: 0,
    dbx: 0,
    dby: 0,
    ball_drawn: false,
    held: Held::new(),
    rng: Rng(0),
    full: false,
    hud: false,
};

fn py(p: &Plat) -> i16 {
    (p.y / FP) as i16
}

impl Game {
    fn reset(&mut self) {
        self.plats = [NO_PLATFORM; NP];
        // A ladder of safe platforms to start on.
        for i in 0..5 {
            self.plats[i] = Plat {
                x: 20 + (i as i16 * 37) % 100,
                y: (40 + i as i32 * 22) * FP,
                kind: SOLID,
                ..NO_PLATFORM
            };
        }
        self.lives = 3;
        self.steps = 0;
        self.score = 0;
        self.new_best = false;
        self.gap = 24 * FP;
        self.acc = 0;
        self.place_ball();
        self.set_phase(Phase::Ready);
    }

    fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
        self.full = true;
    }

    /// Puts the ball on the solid platform nearest mid-screen.
    fn place_ball(&mut self) {
        let mut pick = NO_PLAT;
        let mut dist = i16::MAX;
        for (i, p) in self.plats.iter().enumerate() {
            let d = (py(p) - 70).abs();
            if p.kind == SOLID && py(p) > SPIKES + 20 && d < dist {
                dist = d;
                pick = i as u8;
            }
        }
        if pick == NO_PLAT {
            pick = 0;
            self.plats[0] = Plat { x: 65, y: 70 * FP, kind: SOLID, ..self.plats[0] };
        }
        let p = &mut self.plats[pick as usize];
        p.kind = SOLID;
        self.bx = p.x + PW / 2;
        self.by = p.y - (R as i32 + 1) * FP;
        self.vy = 0;
        self.on = pick;
    }

    /// Climb speed in 1/16 px per step.
    fn speed(&self) -> i32 {
        8 + (self.score / 25).min(14) as i32
    }

    fn tick(&mut self, dt: u32) {
        if self.phase != Phase::Playing && self.phase != Phase::Respawn {
            return;
        }
        self.acc += dt;
        while self.acc >= STEP {
            self.acc -= STEP;
            match self.phase {
                Phase::Playing => self.step(),
                Phase::Respawn => {
                    self.wait -= 1;
                    if self.wait == 0 {
                        self.phase = Phase::Playing;
                    }
                }
                _ => break,
            }
        }
    }

    fn step(&mut self) {
        let speed = self.speed();
        self.steps += 1;
        if self.steps % 10 == 0 {
            self.score += 1;
            self.hud = true;
        }

        // Platforms climb; spawn new ones below the screen.
        let mut lowest = i32::MIN;
        for p in self.plats.iter_mut() {
            if p.kind == EMPTY {
                continue;
            }
            p.y -= speed;
            if py(p) + PH <= SPIKES {
                p.kind = EMPTY;
            } else {
                lowest = lowest.max(p.y);
            }
        }
        if lowest < H as i32 * FP - self.gap {
            if let Some(i) = self.plats.iter().position(|p| p.kind == EMPTY) {
                let spiked = self.score > 5 && self.rng.below(5) == 0;
                self.plats[i] = Plat {
                    x: self.rng.below((W - PW) as u32) as i16,
                    y: H as i32 * FP,
                    kind: if spiked { SPIKED } else { SOLID },
                    heart: !spiked && self.rng.below(14) == 0,
                    ..self.plats[i]
                };
                self.gap = (20 + self.rng.below(12) as i32) * FP;
            }
        }

        // Rolling.
        if self.held.has(4) {
            self.bx -= 2;
        }
        if self.held.has(6) {
            self.bx += 2;
        }
        self.bx = self.bx.clamp(R, W - 1 - R);

        // Riding a platform, or falling onto one.
        if self.on != NO_PLAT {
            let p = self.plats[self.on as usize];
            if p.kind == EMPTY || self.bx + R < p.x || self.bx - R >= p.x + PW {
                self.on = NO_PLAT;
            } else {
                self.by = p.y - (R as i32 + 1) * FP;
                self.vy = 0;
            }
        }
        if self.on == NO_PLAT {
            let before = self.by + (R as i32 + 1) * FP;
            self.vy = (self.vy + 3).min(40);
            self.by += self.vy;
            let after = self.by + (R as i32 + 1) * FP;
            for (i, p) in self.plats.iter().enumerate() {
                if p.kind != EMPTY
                    && before <= p.y + speed
                    && after >= p.y
                    && self.bx + R >= p.x
                    && self.bx - R < p.x + PW
                {
                    self.on = i as u8;
                    self.by = p.y - (R as i32 + 1) * FP;
                    self.vy = 0;
                    break;
                }
            }
        }
        if self.on != NO_PLAT {
            let p = &mut self.plats[self.on as usize];
            if p.kind == SPIKED {
                self.lose_life();
                return;
            }
            if p.heart {
                p.heart = false;
                if self.lives < MAX_LIVES {
                    self.lives += 1;
                    self.hud = true;
                }
            }
        }
        let top = (self.by / FP) as i16 - R;
        if top <= SPIKES || top > H {
            self.lose_life();
        }
    }

    fn lose_life(&mut self) {
        self.lives -= 1;
        self.hud = true;
        if self.lives == 0 {
            if self.score > 0 && (!self.have_best || self.score > self.best) {
                self.best = self.score;
                self.have_best = true;
                self.new_best = true;
                scores::save(api(), PKG, ID, self.score);
            }
            self.set_phase(Phase::Over);
        } else {
            self.place_ball();
            self.phase = Phase::Respawn;
            self.wait = 60;
        }
    }

    fn ball_visible(&self) -> bool {
        match self.phase {
            Phase::Over => false,
            Phase::Respawn => (self.wait / 6) % 2 == 0,
            _ => true,
        }
    }

    fn draw(&mut self, api: &Api) {
        let p = pal();
        if self.full {
            (api.fill_rect)(0, BAR, W as u16, (H - BAR) as u16, p.bg);
            (api.fill_rect)(0, BAR, W as u16, 2, p.alert);
            let mut x = 0;
            while x < W {
                (api.fill_rect)(x, BAR + 2, 5, 1, p.alert);
                (api.fill_rect)(x + 1, BAR + 3, 3, 1, p.alert);
                (api.fill_rect)(x + 2, BAR + 4, 1, 2, p.alert);
                x += 6;
            }
            for pl in self.plats.iter_mut() {
                pl.drawn = false;
                pl.dheart = false;
            }
            self.ball_drawn = false;
            self.hud = true;
        }
        if self.hud {
            self.hud = false;
            (api.fill_rect)(0, 0, W as u16, BAR as u16, p.card);
            for l in 0..self.lives as i16 {
                (api.draw_circle)(8 + l * 10, 7, 3, p.accent, true);
            }
            bar_value(api, b"", self.score, 60);
        }

        // 1. Take the ball off if it moved.
        let bx = self.bx;
        let by = (self.by / FP) as i16;
        let show = self.ball_visible();
        let mut cut = None;
        if self.ball_drawn && (!show || bx != self.dbx || by != self.dby) {
            let (x, y) = (self.dbx - R, self.dby - R);
            clip_fill(api, x, y, 2 * R + 1, 2 * R + 1, p.bg);
            cut = Some((x, y));
            self.ball_drawn = false;
        }

        // 2. Platforms: draw where they are now, then clear what they left.
        for pl in self.plats.iter_mut() {
            let y = py(pl);
            let touched = match cut {
                Some((cx, cy)) => {
                    pl.drawn && cx < pl.x + PW && pl.x < cx + 2 * R + 1 && cy < pl.dy + PH && pl.dy - 6 < cy + 2 * R + 1
                }
                None => false,
            };
            if pl.kind == EMPTY {
                if pl.drawn {
                    clip_fill(api, pl.x, pl.dy, PW, PH, p.bg);
                    if pl.dheart {
                        clip_fill(api, pl.x + PW / 2 - 3, pl.dy - 6, 7, 6, p.bg);
                    }
                    pl.drawn = false;
                    pl.dheart = false;
                }
                continue;
            }
            if pl.drawn && pl.dy == y && pl.dheart == pl.heart && !touched {
                continue;
            }
            if pl.dheart {
                clip_fill(api, pl.x + PW / 2 - 3, pl.dy - 6, 7, 6, p.bg);
            }
            let c = if pl.kind == SPIKED { p.alert } else { p.ok };
            clip_fill(api, pl.x, y, PW, PH, c);
            if pl.kind == SPIKED {
                let mut x = pl.x + 1;
                while x < pl.x + PW {
                    clip_fill(api, x, y, 2, 1, p.bg);
                    x += 4;
                }
            }
            if pl.drawn && pl.dy > y {
                clip_fill(api, pl.x, y + PH, PW, pl.dy - y, p.bg);
            }
            if pl.heart {
                heart(api, pl.x + PW / 2 - 3, y - 6, p.alert);
            }
            pl.dy = y;
            pl.drawn = true;
            pl.dheart = pl.heart;
        }

        // 3. The ball on top.
        if show && !self.ball_drawn && by - R > SPIKES && by - R < H {
            (api.draw_circle)(bx, by, R as u16, p.accent, true);
            self.dbx = bx;
            self.dby = by;
            self.ball_drawn = true;
        }

        if self.full {
            self.full = false;
            let hi = Line::new().s(b"HI ").n(api, self.best);
            let score = Line::new().s(b"SCORE ").n(api, self.score);
            match self.phase {
                Phase::Ready => panel(
                    api,
                    &[
                        (b"RAPID ROLL", p.accent),
                        (b"4 6 ROLL", p.text),
                        (b"AVOID THE SPIKES", p.text),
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
                _ => {}
            }
        }
    }
}

/// fill_rect clipped to the area below the spikes.
fn clip_fill(api: &Api, x: i16, y: i16, w: i16, h: i16, c: u16) {
    let x0 = x.max(0);
    let x1 = (x + w).min(W);
    let y0 = y.max(SPIKES);
    let y1 = (y + h).min(H);
    if x1 > x0 && y1 > y0 {
        (api.fill_rect)(x0, y0, (x1 - x0) as u16, (y1 - y0) as u16, c);
    }
}

fn heart(api: &Api, x: i16, y: i16, c: u16) {
    clip_fill(api, x, y, 3, 1, c);
    clip_fill(api, x + 4, y, 3, 1, c);
    clip_fill(api, x, y + 1, 7, 2, c);
    clip_fill(api, x + 1, y + 3, 5, 1, c);
    clip_fill(api, x + 2, y + 4, 3, 1, c);
    clip_fill(api, x + 3, y + 5, 1, 1, c);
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
            if kind == PRESS {
                match (g.phase, id) {
                    (Phase::Playing | Phase::Respawn, KEY_MENU) => g.set_phase(Phase::Paused),
                    (Phase::Paused | Phase::Ready, 5 | KEY_MENU) => g.set_phase(Phase::Playing),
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
