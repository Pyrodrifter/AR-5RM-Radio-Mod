//! ROCKS: turn, push and shoot. Big rocks break into smaller ones, and everything that
//! leaves the screen comes back on the other side.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const STEP: u32 = 200;
/// Places are in 64ths of a dot.
const F: i32 = 64;
const WIDE: i32 = W as i32 * F;
const TALL: i32 = H as i32 * F;
const ROCKS: usize = 20;
const SHOTS: usize = 4;
/// A quarter turn in eight parts, times 64.
static SIN: [i8; 9] = [0, 12, 24, 36, 45, 53, 59, 63, 64];
static SIZES: [i16; 4] = [0, 4, 8, 13];
static POINTS: [u32; 4] = [0, 10, 5, 2];

fn sin(a: u8) -> i32 {
    let a = a % 32;
    let v = if a % 16 <= 8 { SIN[(a % 16) as usize] } else { SIN[(16 - a % 16) as usize] } as i32;
    if a < 16 { v } else { -v }
}

/// 0 points up, and it goes round with the clock.
fn way(a: u8) -> (i32, i32) {
    (sin(a), -sin(a.wrapping_add(8)))
}

#[derive(Clone, Copy)]
struct Thing {
    x: i32,
    y: i32,
    vx: i32,
    vy: i32,
    /// A rock's size, a shot's time left; 0 is none.
    n: u8,
}

const NONE: Thing = Thing { x: 0, y: 0, vx: 0, vy: 0, n: 0 };

impl Thing {
    fn go(&mut self) {
        self.x = (self.x + self.vx).rem_euclid(WIDE);
        self.y = (self.y + self.vy).rem_euclid(TALL);
    }

    fn at(&self) -> (i16, i16) {
        ((self.x / F) as i16, (self.y / F) as i16)
    }

    /// Closer than this many dots?
    fn near(&self, o: &Thing, dots: i16) -> bool {
        let (a, b) = (self.at(), o.at());
        let (dx, dy) = ((a.0 - b.0) as i32, (a.1 - b.1) as i32);
        dx * dx + dy * dy < dots as i32 * dots as i32
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    Play,
    Over,
}

struct State {
    phase: Phase,
    ship: Thing,
    angle: u8,
    turn: u8,
    rocks: [Thing; ROCKS],
    shots: [Thing; SHOTS],
    /// As they are on the screen.
    drawn: ([Thing; ROCKS], [Thing; SHOTS], Thing, u8, bool),
    /// Steps in which nothing can hit the ship.
    safe: u8,
    wait: u8,
    lives: u32,
    wave: u32,
    score: u32,
    best: u32,
    held: Held,
    time: u32,
    rng: Rng,
    full: bool,
    fresh: bool,
}

static mut STATE: State = State {
    phase: Phase::Ready, ship: NONE, angle: 0, turn: 0, rocks: [NONE; ROCKS], shots: [NONE; SHOTS],
    drawn: ([NONE; ROCKS], [NONE; SHOTS], NONE, 0, false), safe: 0, wait: 0, lives: 0, wave: 0, score: 0, best: 0,
    held: Held::new(), time: 0, rng: Rng::new(), full: true, fresh: false,
};

/// For the tests: the ship and its angle, the rocks that are left, score, lives and wave.
#[allow(dead_code)]
pub fn now() -> ((i16, i16), u8, Vec4, u32, u32, u32) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    let mut near = (0, 0, 0, 0);
    let mut least = i32::MAX;
    for r in s.rocks.iter().filter(|r| r.n > 0) {
        near.3 += 1;
        let (a, b) = (r.at(), s.ship.at());
        let d = ((a.0 - b.0) as i32).pow(2) + ((a.1 - b.1) as i32).pow(2);
        if d < least {
            least = d;
            near = (a.0, a.1, r.n, near.3);
        }
    }
    (s.ship.at(), s.angle, near, s.score, s.lives, s.wave)
}
/// The nearest rock's place and size, and how many there are.
type Vec4 = (i16, i16, u8, u32);

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            s.rng.seed(api);
            s.best = 0;
            fresh(s);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind } => {
            s.held.update(id, kind);
            match (s.phase, id, kind) {
                (Phase::Ready, _, PRESS) => (s.phase, s.full) = (Phase::Play, true),
                (Phase::Over, KEY_MENU, PRESS) => fresh(s),
                (Phase::Play, 5 | KEY_MENU, PRESS) => shoot(s),
                _ => {}
            }
        }
        AppEvent::Tick { dt_100us } if s.phase == Phase::Play => {
            s.time = (s.time + dt_100us).min(STEP * 3);
            while s.time >= STEP && s.phase == Phase::Play {
                s.time -= STEP;
                step(s);
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn fresh(s: &mut State) {
    s.phase = Phase::Ready;
    (s.lives, s.wave, s.score, s.time, s.full) = (3, 0, 0, 0, true);
    s.rocks = [NONE; ROCKS];
    s.shots = [NONE; SHOTS];
    (s.turn, s.wait, s.fresh) = (0, 0, false);
    s.held.clear();
    home(s);
    wave(s);
}

fn home(s: &mut State) {
    s.ship = Thing { x: WIDE / 2, y: TALL / 2, ..NONE };
    (s.angle, s.safe) = (0, 100);
}

fn wave(s: &mut State) {
    s.wave += 1;
    for i in 0..(s.wave as usize + 1).min(5) {
        // On the edges, away from the ship.
        let (x, y) = (s.rng.below(WIDE as u32) as i32, s.rng.below(TALL as u32) as i32);
        s.rocks[i] = if i % 2 == 0 { rock(&mut s.rng, 0, y, 3) } else { rock(&mut s.rng, x, 0, 3) };
    }
}

/// Smaller ones are faster.
fn rock(rng: &mut Rng, x: i32, y: i32, n: u8) -> Thing {
    let d = way(rng.below(32) as u8);
    let v = (5 - n as i32) * 8 + rng.below(12) as i32;
    Thing { x, y, vx: d.0 * v / 64, vy: d.1 * v / 64, n }
}

fn shoot(s: &mut State) {
    let d = way(s.angle);
    if let Some(shot) = s.shots.iter_mut().find(|q| q.n == 0) {
        *shot = Thing { x: s.ship.x + d.0 * 6, y: s.ship.y + d.1 * 6, vx: d.0 * 3 + s.ship.vx, vy: d.1 * 3 + s.ship.vy, n: 32 };
        shot.x = shot.x.rem_euclid(WIDE);
        shot.y = shot.y.rem_euclid(TALL);
    }
}

fn step(s: &mut State) {
    s.fresh = true;
    let left = s.held.has(4) || s.held.has(KEY_UP);
    let right = s.held.has(6) || s.held.has(KEY_DOWN);
    if left != right {
        // At once, then a little slower for as long as it's held.
        if s.turn == 0 {
            s.angle = (s.angle + if left { 31 } else { 1 }) % 32;
            s.turn = 2;
        } else {
            s.turn -= 1;
        }
    } else {
        s.turn = 0;
    }
    if s.held.has(2) {
        let d = way(s.angle);
        s.ship.vx = (s.ship.vx + d.0 / 16).clamp(-110, 110);
        s.ship.vy = (s.ship.vy + d.1 / 16).clamp(-110, 110);
    } else {
        s.ship.vx -= s.ship.vx.signum() * (s.ship.vx.abs() + 63) / 64;
        s.ship.vy -= s.ship.vy.signum() * (s.ship.vy.abs() + 63) / 64;
    }
    s.ship.go();
    s.safe = s.safe.saturating_sub(1);
    for q in s.shots.iter_mut().filter(|q| q.n > 0) {
        q.go();
        q.n -= 1;
    }
    let mut left = 0;
    for i in 0..ROCKS {
        if s.rocks[i].n == 0 {
            continue;
        }
        s.rocks[i].go();
        let r = s.rocks[i];
        let size = SIZES[r.n as usize];
        if let Some(q) = s.shots.iter_mut().find(|q| q.n > 0 && q.near(&r, size + 2)) {
            q.n = 0;
            s.score += POINTS[r.n as usize];
            s.best = s.best.max(s.score);
            s.rocks[i] = if r.n > 1 { rock(&mut s.rng, r.x, r.y, r.n - 1) } else { NONE };
            if r.n > 1 {
                if let Some(k) = s.rocks.iter().position(|k| k.n == 0) {
                    s.rocks[k] = rock(&mut s.rng, r.x, r.y, r.n - 1);
                }
            }
        } else if s.safe == 0 && s.ship.near(&r, size + 3) {
            s.lives -= 1;
            home(s);
            if s.lives == 0 {
                (s.phase, s.full) = (Phase::Over, true);
                return;
            }
        }
        left += u32::from(s.rocks[i].n > 0);
    }
    if left == 0 {
        s.wait += 1;
        if s.wait == 50 {
            s.wait = 0;
            s.safe = s.safe.max(60);
            wave(s);
        }
    }
}

/// An uneven ring of eight sides.
fn ring(api: &Api, r: &Thing, i: usize, color: u16) {
    let (x, y) = r.at();
    let size = SIZES[r.n as usize] as i32;
    let corner = |k: usize| {
        let d = way(k as u8 % 8 * 4 + i as u8);
        let out = size * if (k % 8 + i) % 3 == 0 { 3 } else { 4 } / 4;
        (x + (d.0 * out / 64) as i16, y + (d.1 * out / 64) as i16)
    };
    for k in 0..8 {
        let (a, b) = (corner(k), corner(k + 1));
        (api.draw_line)(a.0, a.1, b.0, b.1, color);
    }
}

fn ship(api: &Api, s: &Thing, angle: u8, fire: bool, color: u16) {
    let (x, y) = s.at();
    let to = |a: u8, dots: i32| {
        let d = way(angle.wrapping_add(a));
        (x + (d.0 * dots / 64) as i16, y + (d.1 * dots / 64) as i16)
    };
    let (nose, l, r, back) = (to(0, 7), to(12, 6), to(20, 6), to(16, 2));
    for (a, b) in [(nose, l), (l, back), (back, r), (r, nose)] {
        (api.draw_line)(a.0, a.1, b.0, b.1, color);
    }
    if fire {
        let end = to(16, 7);
        (api.draw_line)(back.0, back.1, end.0, end.1, color);
    }
}

fn dot(api: &Api, q: &Thing, color: u16) {
    let (x, y) = q.at();
    (api.fill_rect)(x.min(W - 2), y.min(H - 2), 2, 2, color);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let full = core::mem::replace(&mut s.full, false);
    if !full && !core::mem::replace(&mut s.fresh, false) {
        return;
    }
    if full {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
    } else {
        let (rocks, shots, at, angle, fire) = &s.drawn;
        for (i, r) in rocks.iter().enumerate().filter(|r| r.1.n > 0) {
            ring(api, r, i, p.bg);
        }
        for q in shots.iter().filter(|q| q.n > 0) {
            dot(api, q, p.bg);
        }
        ship(api, at, *angle, *fire, p.bg);
    }
    for (i, r) in s.rocks.iter().enumerate().filter(|r| r.1.n > 0) {
        ring(api, r, i, p.text);
    }
    for q in s.shots.iter().filter(|q| q.n > 0) {
        dot(api, q, p.accent);
    }
    let fire = s.held.has(2) && s.phase == Phase::Play;
    // Blinks while nothing can hit it.
    ship(api, &s.ship, s.angle, fire, if s.safe / 8 % 2 == 1 { p.line } else { p.accent });
    s.drawn = (s.rocks, s.shots, s.ship, s.angle, fire);
    text(api, 4, 2, Num::new(api, s.score).as_bytes(), p.dim, p.bg, F6);
    text_right(api, 156, 2, Line::new().s(b"SHIPS ").n(api, s.lives).as_bytes(), p.dim, p.bg, F6);
    match s.phase {
        Phase::Ready => panel(api, &[(b"ROCKS", p.accent), (b"4 6 TURN  2 PUSH", p.text), (b"5 SHOOT", p.text), (b"ANY KEY STARTS", p.dim)]),
        Phase::Over => {
            let (now, best) = (Line::new().s(b"SCORE ").n(api, s.score), Line::new().s(b"BEST ").n(api, s.best));
            panel(api, &[(now.as_bytes(), p.text), (best.as_bytes(), p.dim), (b"MENU AGAIN", p.dim)]);
        }
        Phase::Play => {}
    }
}
