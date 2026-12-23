//! LANDER: put the ship down gently on the flat pad. Hold 2 or 5 for the engine, 4 and 6
//! for the sides.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const SHIP_W: i16 = 9;
const SHIP_H: i16 = 8;
/// The sky starts here, under the gauges.
const SKY: i16 = 25;
/// Everything moves 50 times a second, in 256ths of a pixel.
const STEP: u32 = 200;
const GRAVITY: i32 = 2;
const ENGINE: i32 = 5;
const SIDE: i32 = 3;
/// The fastest that it can land.
const SOFT: i32 = 100;
const SOFT_SIDE: i32 = 60;
const HILLS: usize = 16;

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    Fly,
    Down,
    Crash,
}

struct State {
    phase: Phase,
    level: u32,
    best: u32,
    x: i32,
    y: i32,
    vx: i32,
    vy: i32,
    fuel: i32,
    /// The ground's height at each hill, and the pad's place and width.
    hills: [u8; HILLS + 1],
    pad: i16,
    pad_w: i16,
    /// The key that's held.
    key: u8,
    time: u32,
    gauge: u32,
    drawn: (i16, i16),
    rng: Rng,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State {
    phase: Phase::Ready,
    level: 1,
    best: 0,
    x: 0,
    y: 0,
    vx: 0,
    vy: 0,
    fuel: 0,
    hills: [110; HILLS + 1],
    pad: 60,
    pad_w: 30,
    key: 0,
    time: 0,
    gauge: 0,
    drawn: (0, SKY),
    rng: Rng::new(),
    full: true,
    dirty: true,
};

fn state() -> &'static mut State {
    unsafe { &mut *core::ptr::addr_of_mut!(STATE) }
}

/// For the tests: the ship's middle and foot, its speed, and the pad's middle and height.
#[allow(dead_code)]
pub fn flight() -> (i32, i32, i32, i32, i32, i32) {
    let s = state();
    ((s.x >> 8) + SHIP_W as i32 / 2, (s.y >> 8) + SHIP_H as i32, s.vx, s.vy, (s.pad + s.pad_w / 2) as i32, ground(s, s.pad) as i32)
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = state();
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            (s.level, s.best) = (1, 0);
            place(api, s);
            s.phase = Phase::Ready;
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: KEY_MENU, kind: PRESS } if s.phase != Phase::Fly => {
            match s.phase {
                Phase::Down => {
                    s.level += 1;
                    place(api, s);
                }
                Phase::Crash => {
                    s.level = 1;
                    place(api, s);
                }
                _ => {}
            }
            s.phase = Phase::Fly;
            s.full = true;
        }
        AppEvent::Key { id, kind: PRESS } => s.key = id,
        AppEvent::Key { kind: RELEASE, .. } => s.key = 0,
        AppEvent::Tick { dt_100us } if s.phase == Phase::Fly => {
            s.time += dt_100us.min(1_000);
            while s.time >= STEP && s.phase == Phase::Fly {
                s.time -= STEP;
                fly(s);
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

/// New hills with a pad in them, narrower each level, and the ship at the top.
fn place(api: &Api, s: &mut State) {
    s.rng.seed(api);
    for h in &mut s.hills {
        *h = 88 + s.rng.below(36) as u8;
    }
    s.pad_w = 32 - (s.level as i16).min(9) * 2;
    s.pad = 10 + s.rng.below((W - 20 - s.pad_w) as u32) as i16;
    s.x = (20 + s.rng.below(110) as i32) << 8;
    s.y = (SKY as i32 + 1) << 8;
    s.vx = s.rng.below(120) as i32 - 60;
    (s.vy, s.time, s.key, s.full) = (0, 0, 0, true);
    s.fuel = 412 - (s.level as i32).min(10) * 12;
}

/// The top of the ground at `x`.
fn ground(s: &State, x: i16) -> i16 {
    let x = if x >= s.pad && x < s.pad + s.pad_w { s.pad + s.pad_w / 2 } else { x };
    let (i, part) = (x as usize / 10, x % 10);
    let (a, b) = (s.hills[i] as i16, s.hills[i + 1] as i16);
    a + (b - a) * part / 10
}

fn thrust(s: &State) -> bool {
    matches!(s.key, 2 | 5 | KEY_UP) && s.fuel > 0
}

fn fly(s: &mut State) {
    s.vy += GRAVITY;
    if thrust(s) {
        s.vy -= ENGINE;
        s.fuel -= 1;
    }
    if s.fuel > 0 && (s.key == 4 || s.key == 6) {
        s.vx += if s.key == 4 { -SIDE } else { SIDE };
        s.fuel -= 1;
    }
    s.x += s.vx;
    s.y += s.vy;
    let most = ((W - SHIP_W - 1) as i32) << 8;
    if s.x < 256 || s.x > most {
        s.x = s.x.clamp(256, most);
        s.vx = 0;
    }
    if s.y < (SKY as i32) << 8 {
        s.y = (SKY as i32) << 8;
        s.vy = 0;
    }
    s.dirty = true;
    let (x, y) = ((s.x >> 8) as i16, (s.y >> 8) as i16);
    let top = (x..x + SHIP_W).map(|x| ground(s, x)).min().unwrap_or(H);
    if y + SHIP_H >= top {
        let on_pad = x >= s.pad && x + SHIP_W <= s.pad + s.pad_w;
        s.y = ((top - SHIP_H) as i32) << 8;
        s.key = 0;
        s.full = true;
        if on_pad && s.vy <= SOFT && s.vx.abs() <= SOFT_SIDE {
            s.phase = Phase::Down;
            s.best = s.best.max(s.level);
        } else {
            s.phase = Phase::Crash;
        }
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let (x, y) = ((s.x >> 8) as i16, (s.y >> 8) as i16);
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"LANDER", Line::new().s(b"LEVEL ").n(api, s.level).as_bytes());
        for x in 0..W {
            let g = ground(s, x);
            let pad = x >= s.pad && x < s.pad + s.pad_w;
            (api.fill_rect)(x, g, 1, (H - g) as u16, p.card_hi);
            (api.fill_rect)(x, g, 1, if pad { 3 } else { 1 }, if pad { p.ok } else { p.dim });
        }
        s.gauge = 0;
        s.drawn = (x, y);
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    // Off the old place first. It never goes under the ground, and the flame doesn't either.
    let (old_x, old_y) = s.drawn;
    clear(api, s, old_x, old_y);
    s.drawn = (x, y);
    if s.phase == Phase::Crash {
        for (dx, dy, w) in [(-3, 5, 4), (2, 6, 3), (5, 2, 3), (9, 5, 3), (1, 0, 2), (7, -2, 2)] {
            (api.fill_rect)((x + dx).clamp(0, W - 5), y + dy, w, 2, p.alert);
        }
    } else {
        (api.fill_rect)(x + 2, y, 5, 5, p.text);
        (api.fill_rect)(x + 3, y + 1, 3, 2, p.accent);
        (api.fill_rect)(x + 1, y + 4, 7, 2, p.text);
        for dx in [0, 7] {
            (api.fill_rect)(x + dx, y + 6, 2, 2, p.dim);
        }
        if thrust(s) && s.phase == Phase::Fly {
            (api.fill_rect)(x + 3, y + 6, 3, flame(s, x, y, 4) as u16 + 2, p.warn);
        }
    }
    let gauge = s.gauge;
    s.gauge = (gauge + 1) % 8;
    if gauge == 0 || s.phase != Phase::Fly {
        (api.fill_rect)(0, 15, W as u16, 9, p.bg);
        let speed = |v: i32| (v.unsigned_abs() + 9) / 10;
        let x = text(api, 4, 16, Line::new().s(b"FUEL ").n(api, (s.fuel / 4) as u32).as_bytes(), if s.fuel < 80 { p.alert } else { p.dim }, p.bg, F5);
        let down = Line::new().s(if s.vy < 0 { b"UP " } else { b"DOWN " }).n(api, speed(s.vy));
        let x = text(api, x + 12, 16, down.as_bytes(), if s.vy > SOFT { p.alert } else { p.ok }, p.bg, F5);
        let side = Line::new().s(b"SIDE ").n(api, speed(s.vx));
        text(api, x + 12, 16, side.as_bytes(), if s.vx.abs() > SOFT_SIDE { p.alert } else { p.ok }, p.bg, F5);
    }
    match s.phase {
        Phase::Ready => panel(api, &[(b"LAND ON THE GREEN", p.text), (b"SLOWER THAN 10", p.text), (b"2 ENGINE  4 6 SIDES", p.dim), (b"MENU START", p.accent)]),
        Phase::Down => panel(api, &[(b"LANDED!", p.ok), (b"MENU NEXT LEVEL", p.dim)]),
        Phase::Crash => panel(api, &[(b"CRASHED", p.alert), (Line::new().s(b"BEST LEVEL ").n(api, s.best).as_bytes(), p.text), (b"MENU START AGAIN", p.dim)]),
        Phase::Fly => {}
    }
}

/// How far under the ship there's sky, up to `most`.
fn flame(s: &State, x: i16, y: i16, most: i16) -> i16 {
    let top = (x..x + SHIP_W).map(|x| ground(s, x)).min().unwrap_or(H);
    (top - y - SHIP_H).clamp(0, most)
}

fn clear(api: &Api, s: &State, x: i16, y: i16) {
    (api.fill_rect)(x, y, SHIP_W as u16, (SHIP_H + flame(s, x, y, 4)) as u16, pal().bg);
}
