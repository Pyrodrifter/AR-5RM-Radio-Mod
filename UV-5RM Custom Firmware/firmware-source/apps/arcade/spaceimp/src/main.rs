//! SPACE IMPACT: a side-scrolling shooter. Drones fly straight, wavers weave
//! up and down, gunners take two hits and shoot back. Three lives; the waves
//! get faster and denser as the score climbs.
//!
//! 2 4 6 8 (or the arrows) move and the ship fires by itself (the keypad
//! reads one key at a time, so you couldn't move and hold fire together).
//! 5 starts, MENU pauses, EXIT goes back.
#![no_std]
#![no_main]

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const PKG: &[u8] = b"ARCADE";
const ID: u8 = 2;

/// One game step, in 100 us units.
const STEP: u32 = 250;

// Sprite ids ("looks"); 0 draws nothing.
const NONE: u8 = 0;
const SHIP: u8 = 1;
const DRONE: u8 = 2;
const WAVER: u8 = 3;
const GUNNER: u8 = 4;
const BOOM: u8 = 5;
const SHOT: u8 = 6;
const BOMB: u8 = 7;

// Object table layout.
const PLAYER: usize = 0;
const MOBS: usize = 1;
const MOB_N: usize = 8;
const SHOTS: usize = MOBS + MOB_N;
const SHOT_N: usize = 5;
const BOMBS: usize = SHOTS + SHOT_N;
const BOMB_N: usize = 6;
const OBJS: usize = BOMBS + BOMB_N;

const FIELD_TOP: i16 = BAR + 1;

struct Sprite {
    w: i16,
    rows: &'static [u16],
}

static SPRITES: [Sprite; 8] = [
    Sprite { w: 0, rows: &[] },
    // SHIP
    Sprite {
        w: 10,
        rows: &[
            0b1100000000,
            0b1111000000,
            0b0111111100,
            0b0111111111,
            0b0111111100,
            0b1111000000,
            0b1100000000,
        ],
    },
    // DRONE
    Sprite {
        w: 8,
        rows: &[
            0b00111111,
            0b01101101,
            0b11111111,
            0b11111111,
            0b01101101,
            0b00111111,
        ],
    },
    // WAVER
    Sprite {
        w: 7,
        rows: &[
            0b0001000,
            0b0011100,
            0b0110110,
            0b1110111,
            0b0110110,
            0b0011100,
            0b0001000,
        ],
    },
    // GUNNER
    Sprite {
        w: 9,
        rows: &[
            0b000011111,
            0b001111111,
            0b111101011,
            0b111111111,
            0b111101011,
            0b001111111,
            0b000011111,
        ],
    },
    // BOOM
    Sprite {
        w: 7,
        rows: &[
            0b1001001,
            0b0101010,
            0b0011100,
            0b1110111,
            0b0011100,
            0b0101010,
            0b1001001,
        ],
    },
    // SHOT
    Sprite { w: 5, rows: &[0b11111] },
    // BOMB
    Sprite { w: 3, rows: &[0b111, 0b111] },
];

fn color(look: u8) -> u16 {
    let p = pal();
    match look {
        SHIP => p.accent,
        DRONE => p.ok,
        WAVER => p.warn,
        GUNNER => p.alert,
        BOOM => p.warn,
        SHOT => p.text,
        _ => p.alert,
    }
}

#[derive(Clone, Copy)]
struct Obj {
    x: i16,
    y: i16,
    look: u8,
    hp: u8,
    /// Per-object clock in steps.
    t: u16,
    /// Waver: centre line of its weave.
    base: i16,
}

#[derive(Clone, Copy)]
struct Drawn {
    x: i16,
    y: i16,
    look: u8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ready,
    Playing,
    Paused,
    Over,
}

struct Game {
    objs: [Obj; OBJS],
    drawn: [Drawn; OBJS],
    phase: Phase,
    acc: u32,
    lives: u8,
    invuln: u16,
    cooldown: u8,
    spawn_in: u16,
    score: u32,
    best: u32,
    have_best: bool,
    new_best: bool,
    held: Held,
    rng: Rng,
    full: bool,
    hud: bool,
}

const NO_OBJ: Obj = Obj { x: 0, y: 0, look: NONE, hp: 0, t: 0, base: 0 };
const NO_DRAWN: Drawn = Drawn { x: 0, y: 0, look: NONE };

static mut GAME: Game = Game {
    objs: [NO_OBJ; OBJS],
    drawn: [NO_DRAWN; OBJS],
    phase: Phase::Ready,
    acc: 0,
    lives: 0,
    invuln: 0,
    cooldown: 0,
    spawn_in: 0,
    score: 0,
    best: 0,
    have_best: false,
    new_best: false,
    held: Held::new(),
    rng: Rng(0),
    full: false,
    hud: false,
};

fn h(look: u8) -> i16 {
    SPRITES[look as usize].rows.len() as i16
}

fn w(look: u8) -> i16 {
    SPRITES[look as usize].w
}

fn hit(a: &Obj, b: &Obj) -> bool {
    a.look != NONE
        && b.look != NONE
        && a.x < b.x + w(b.look)
        && b.x < a.x + w(a.look)
        && a.y < b.y + h(b.look)
        && b.y < a.y + h(a.look)
}

impl Game {
    fn reset(&mut self) {
        self.objs = [NO_OBJ; OBJS];
        self.objs[PLAYER] = Obj { x: 4, y: 64, look: SHIP, ..NO_OBJ };
        self.acc = 0;
        self.lives = 3;
        self.invuln = 0;
        self.cooldown = 0;
        self.spawn_in = 20;
        self.score = 0;
        self.new_best = false;
        self.set_phase(Phase::Ready);
    }

    fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
        self.full = true;
    }

    fn level(&self) -> u16 {
        (1 + self.score / 150).min(7) as u16
    }

    fn tick(&mut self, dt: u32) {
        if self.phase != Phase::Playing {
            return;
        }
        self.acc += dt;
        while self.acc >= STEP && self.phase == Phase::Playing {
            self.acc -= STEP;
            self.step();
        }
    }

    fn free(&self, from: usize, n: usize) -> Option<usize> {
        (from..from + n).find(|&i| self.objs[i].look == NONE)
    }

    fn step(&mut self) {
        let level = self.level();
        let held = &self.held;
        // Player.
        {
            let p = &mut self.objs[PLAYER];
            if held.has(2) || held.has(KEY_UP) {
                p.y -= 2;
            }
            if held.has(8) || held.has(KEY_DOWN) {
                p.y += 2;
            }
            if held.has(4) {
                p.x -= 2;
            }
            if held.has(6) {
                p.x += 2;
            }
            p.x = p.x.clamp(1, 70);
            p.y = p.y.clamp(FIELD_TOP, H - h(SHIP));
        }
        // The keypad reads one key at a time, so moving and holding 5 can't
        // happen together: the ship fires by itself instead.
        if self.cooldown > 0 {
            self.cooldown -= 1;
        } else {
            self.fire();
        }
        if self.invuln > 0 {
            self.invuln -= 1;
        }

        // Spawning.
        if self.spawn_in > 0 {
            self.spawn_in -= 1;
        } else {
            self.spawn_in = 62 - level * 6 + self.rng.below(20) as u16;
            if let Some(i) = self.free(MOBS, MOB_N) {
                let roll = self.rng.below(10) as u16;
                let look = if roll < 2 + level / 2 { GUNNER } else if roll < 5 + level / 3 { WAVER } else { DRONE };
                let y = FIELD_TOP + 14 + self.rng.below((H - FIELD_TOP - 36) as u32) as i16;
                self.objs[i] = Obj {
                    x: W,
                    y,
                    look,
                    hp: if look == GUNNER { 2 } else { 1 },
                    t: self.rng.below(48) as u16,
                    base: y,
                };
            }
        }

        // Enemies.
        let fast = level >= 4;
        for i in MOBS..MOBS + MOB_N {
            let o = &mut self.objs[i];
            o.t = o.t.wrapping_add(1);
            match o.look {
                DRONE => o.x -= 1 + (fast && o.t % 2 == 0) as i16,
                WAVER => {
                    o.x -= 1;
                    let ph = (o.t % 48) as i16;
                    let tri = if ph < 24 { ph } else { 48 - ph };
                    o.y = o.base - 12 + tri;
                }
                GUNNER => {
                    if o.t % 2 == 0 || fast {
                        o.x -= 1;
                    }
                }
                BOOM => {
                    if o.t > 8 {
                        o.look = NONE;
                    }
                }
                _ => {}
            }
            if o.look != NONE && o.x < -12 {
                o.look = NONE;
            }
        }
        // Gunners shoot.
        for i in MOBS..MOBS + MOB_N {
            let o = self.objs[i];
            if o.look == GUNNER && o.t % 45 == 20 && o.x < W - 12 {
                if let Some(b) = self.free(BOMBS, BOMB_N) {
                    self.objs[b] = Obj { x: o.x - 3, y: o.y + 3, look: BOMB, ..NO_OBJ };
                }
            }
        }

        // Shots and bombs.
        for i in SHOTS..SHOTS + SHOT_N {
            let s = &mut self.objs[i];
            if s.look == SHOT {
                s.x += 5;
                if s.x >= W {
                    s.look = NONE;
                }
            }
        }
        for i in BOMBS..BOMBS + BOMB_N {
            let b = &mut self.objs[i];
            if b.look == BOMB {
                b.x -= 3;
                if b.x < -4 {
                    b.look = NONE;
                }
            }
        }

        // Shots hit enemies.
        for s in SHOTS..SHOTS + SHOT_N {
            for m in MOBS..MOBS + MOB_N {
                let mob = self.objs[m];
                if mob.look == BOOM || !hit(&self.objs[s], &mob) {
                    continue;
                }
                self.objs[s].look = NONE;
                let o = &mut self.objs[m];
                o.hp -= 1;
                if o.hp == 0 {
                    self.score += match o.look {
                        DRONE => 5,
                        WAVER => 10,
                        _ => 20,
                    };
                    self.hud = true;
                    *o = Obj { x: o.x, y: o.y, look: BOOM, ..NO_OBJ };
                }
                break;
            }
        }

        // Enemies and bombs hit the player.
        if self.invuln == 0 {
            let player = self.objs[PLAYER];
            for i in MOBS..OBJS {
                let o = self.objs[i];
                if o.look == SHOT || o.look == BOOM || !hit(&player, &o) {
                    continue;
                }
                self.objs[i] = if o.look == BOMB { NO_OBJ } else { Obj { x: o.x, y: o.y, look: BOOM, ..NO_OBJ } };
                self.lose_life();
                break;
            }
        }
    }

    fn fire(&mut self) {
        if let Some(i) = self.free(SHOTS, SHOT_N) {
            let p = self.objs[PLAYER];
            self.objs[i] = Obj { x: p.x + 9, y: p.y + 3, look: SHOT, ..NO_OBJ };
            self.cooldown = 9;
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
            self.invuln = 80;
        }
    }

    /// What object `i` should look like on screen right now.
    fn look(&self, i: usize) -> u8 {
        let o = &self.objs[i];
        if i == PLAYER && (self.phase == Phase::Over || (self.invuln > 0 && (self.invuln / 4) % 2 == 1)) {
            NONE
        } else {
            o.look
        }
    }

    fn draw(&mut self, api: &Api) {
        let p = pal();
        if self.full {
            (api.fill_rect)(0, BAR, W as u16, (H - BAR) as u16, p.bg);
            self.drawn = [NO_DRAWN; OBJS];
            self.hud = true;
        }
        if self.hud {
            self.hud = false;
            (api.fill_rect)(0, 0, W as u16, BAR as u16, p.card);
            for l in 0..self.lives as i16 {
                sprite(api, 4 + l * 12, 3, SHIP, p.accent);
            }
            bar_value(api, b"", self.score, 60);
        }

        // Erase everything that moved, changed or vanished.
        let mut erased = [NO_DRAWN; OBJS];
        let mut n = 0;
        for i in 0..OBJS {
            let d = self.drawn[i];
            let o = &self.objs[i];
            let look = self.look(i);
            if d.look != NONE && (d.look != look || d.x != o.x || d.y != o.y) {
                erase(api, &d, p.bg);
                erased[n] = d;
                n += 1;
                self.drawn[i].look = NONE;
            }
        }
        // Repaint anything an erase cut into.
        for i in 0..OBJS {
            let d = self.drawn[i];
            if d.look == NONE {
                continue;
            }
            for e in &erased[..n] {
                if d.x < e.x + w(e.look) && e.x < d.x + w(d.look) && d.y < e.y + h(e.look) && e.y < d.y + h(d.look) {
                    self.drawn[i].look = NONE;
                    break;
                }
            }
        }
        for i in 0..OBJS {
            let look = self.look(i);
            if look != NONE && self.drawn[i].look == NONE {
                let o = &self.objs[i];
                sprite(api, o.x, o.y, look, color(look));
                self.drawn[i] = Drawn { x: o.x, y: o.y, look };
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
                        (b"SPACE IMPACT", p.accent),
                        (b"2 4 6 8 MOVE", p.text),
                        (b"AUTO FIRE", p.text),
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

/// Draws a sprite as horizontal runs, clipped to the play field.
fn sprite(api: &Api, x: i16, y: i16, look: u8, c: u16) {
    let s = &SPRITES[look as usize];
    for (r, &bits) in s.rows.iter().enumerate() {
        let yy = y + r as i16;
        let mut col = 0;
        while col < s.w {
            if bits & (1 << (s.w - 1 - col)) == 0 {
                col += 1;
                continue;
            }
            let start = col;
            while col < s.w && bits & (1 << (s.w - 1 - col)) != 0 {
                col += 1;
            }
            let x0 = (x + start).max(0);
            let x1 = (x + col).min(W);
            if x1 > x0 && yy >= 0 && yy < H {
                (api.fill_rect)(x0, yy, (x1 - x0) as u16, 1, c);
            }
        }
    }
}

fn erase(api: &Api, d: &Drawn, bg: u16) {
    let x0 = d.x.max(0);
    let x1 = (d.x + w(d.look)).min(W);
    let y0 = d.y.max(FIELD_TOP - 1);
    let y1 = (d.y + h(d.look)).min(H);
    if x1 > x0 && y1 > y0 {
        (api.fill_rect)(x0, y0, (x1 - x0) as u16, (y1 - y0) as u16, bg);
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
            if kind == PRESS {
                match (g.phase, id) {
                    (Phase::Playing, KEY_MENU) => g.set_phase(Phase::Paused),
                    (Phase::Playing, 5) if g.cooldown == 0 => g.fire(),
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
