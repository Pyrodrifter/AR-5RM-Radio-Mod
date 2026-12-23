//! CACTUS RUN: jump over what comes. Hold the key for a higher jump.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/clip.rs"]
mod clip;
use clip::{fill, sprite};

const STEP: u32 = 160;
const F: i16 = 16;
const TOP: i16 = 15;
const GROUND: i16 = 108;
const RUN_X: i16 = 18;
const TALL: i16 = 15;
const N: usize = 3;
static BODY: [u16; 11] = [
    0b0000001111100000, 0b0000001011110000, 0b0000001111110000, 0b0000001110000000, 0b1000011111000000, 0b1100111110100000,
    0b1111111110000000, 0b0111111110000000, 0b0011111100000000, 0b0001111100000000, 0b0000111000000000,
];
static LEGS: [[u16; 4]; 3] = [
    [0b0000101000000000, 0b0000101000000000, 0b0001001000000000, 0b0001101100000000],
    [0b0000101000000000, 0b0001100100000000, 0b0001000110000000, 0b0001100000000000],
    [0b0000101000000000, 0b0001001000000000, 0b0001101000000000, 0b0000001100000000],
];

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    Play,
    Over,
}

/// Where it starts, how wide and tall it is. A width of 0 is none.
type Thing = (i16, i16, i16);

struct State {
    phase: Phase,
    y: i16,
    speed: i16,
    hold: bool,
    things: [Thing; N],
    /// Steps until the next one.
    gap: i16,
    pace: i16,
    far: u32,
    best: u32,
    shown: u32,
    /// Runner's top, and how far the things moved since they were drawn.
    was: i16,
    moved: i16,
    part: i16,
    time: u32,
    rng: Rng,
    full: bool,
}

static mut STATE: State = State {
    phase: Phase::Ready, y: 0, speed: 0, hold: false, things: [(0, 0, 0); N], gap: 0, pace: 0, far: 0, best: 0, shown: 0,
    was: 0, moved: 0, part: 0, time: 0, rng: Rng::new(), full: true,
};

/// For the tests: the next thing in front, whether it's over, and the distance.
#[allow(dead_code)]
pub fn now() -> (Option<Thing>, bool, u32) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    (s.things.iter().filter(|t| t.1 > 0 && t.0 + t.1 > RUN_X).min_by_key(|t| t.0).copied(), s.phase == Phase::Over, s.far / 8)
}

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
        AppEvent::Key { id: 2 | 5 | KEY_UP | KEY_MENU, kind: PRESS } => match s.phase {
            Phase::Play if s.y == 0 => (s.speed, s.hold) = (58, true),
            Phase::Play => {}
            Phase::Ready => (s.phase, s.full) = (Phase::Play, true),
            Phase::Over => fresh(s),
        },
        AppEvent::Key { kind: RELEASE, .. } => s.hold = false,
        AppEvent::Tick { dt_100us } if s.phase == Phase::Play => {
            s.time = (s.time + dt_100us).min(STEP * 4);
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
    (s.phase, s.y, s.speed, s.hold) = (Phase::Ready, 0, 0, false);
    (s.things, s.gap, s.pace, s.far) = ([(0, 0, 0); N], 50, 34, 0);
    (s.was, s.moved, s.part, s.time, s.full) = (0, 0, 0, 0, true);
}

fn step(s: &mut State) {
    // Up fast, and down slower for as long as the key is held.
    s.y += s.speed;
    s.speed -= if s.hold && s.speed > 0 { 3 } else { 5 };
    if s.y <= 0 {
        (s.y, s.speed) = (0, 0);
    }
    s.part += s.pace;
    let by = s.part / F;
    s.part %= F;
    s.moved += by;
    s.far += by as u32;
    // Faster every 60 or so.
    s.pace = (34 + (s.far / 480) as i16 * 2).min(64);
    s.gap -= 1;
    for t in &mut s.things {
        if t.1 > 0 {
            t.0 -= by;
            if t.0 + t.1 <= 0 {
                t.1 = 0;
            } else if t.0 + 1 < RUN_X + 11 && t.0 + t.1 > RUN_X + 4 && s.y / F < t.2 - 1 {
                s.phase = Phase::Over;
                s.full = true;
            }
        }
        if t.1 == 0 && s.gap <= 0 {
            let wide = 1 + s.rng.below(3) as i16;
            *t = (W, wide * 6, 10 + s.rng.below(4) as i16 * 3);
            s.gap = 42 + s.rng.below(50) as i16;
        }
    }
    s.best = s.best.max(s.far / 8);
}

fn cactus(api: &Api, t: Thing, color: u16) {
    for i in 0..t.1 / 6 {
        let x = t.0 + i * 6;
        // Trunks of different height, each with an arm.
        let h = t.2 - i % 2 * 3;
        fill(api, TOP, x + 2, GROUND - h, 2, h, color);
        fill(api, TOP, x, GROUND - h + 3, 1, 4, color);
        fill(api, TOP, x + 1, GROUND - h + 6, 1, 1, color);
        fill(api, TOP, x + 4, GROUND - h + 5, 1, 1, color);
        fill(api, TOP, x + 5, GROUND - h + 2, 1, 4, color);
    }
}

fn runner(api: &Api, s: &State, y: i16, color: u16) {
    let top = GROUND - TALL - y;
    sprite(api, TOP, RUN_X, top, &BODY, color);
    let legs = if y > 0 || s.phase != Phase::Play { 0 } else { 1 + (s.far / 10 % 2) as usize };
    sprite(api, TOP, RUN_X, top + 11, &LEGS[legs], color);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let full = core::mem::replace(&mut s.full, false);
    let y = s.y / F;
    if full {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"CACTUS", b"");
        (api.fill_rect)(0, GROUND, W as u16, 1, p.line);
        s.shown = u32::MAX;
    } else if s.phase == Phase::Play && (s.moved > 0 || y != s.was) {
        for &t in s.things.iter().filter(|t| t.0 + s.moved < W) {
            cactus(api, (t.0 + s.moved, t.1, t.2), p.bg);
        }
        fill(api, TOP, 0, GROUND - 20, 8, 20, p.bg);
        (api.fill_rect)(RUN_X, GROUND - TALL - s.was, 13, TALL as u16, p.bg);
        // Stones, so the ground moves too.
        for i in 0..5 {
            let at = |far: i32| (i * 37 - far).rem_euclid(180) as i16;
            fill(api, TOP, at(s.far as i32 - s.moved as i32), GROUND + 5 + i as i16 % 3 * 4, 4, 1, p.bg);
            fill(api, TOP, at(s.far as i32), GROUND + 5 + i as i16 % 3 * 4, 4, 1, p.line);
        }
    } else {
        return;
    }
    for &t in s.things.iter().filter(|t| t.1 > 0) {
        cactus(api, t, p.ok);
    }
    runner(api, s, y, if s.phase == Phase::Over { p.alert } else { p.text });
    (s.was, s.moved) = (y, 0);
    let far = s.far / 8;
    if far != s.shown {
        s.shown = far;
        bar_text(api, far, s.best);
    }
    match s.phase {
        Phase::Ready => panel(api, &[(b"5 JUMPS", p.text), (b"HOLD FOR HIGHER", p.dim), (b"5 STARTS", p.dim)]),
        Phase::Over => {
            let line = Line::new().s(b"YOU RAN ").n(api, far);
            panel(api, &[(line.as_bytes(), p.text), (b"5 AGAIN", p.dim)]);
        }
        Phase::Play => {}
    }
}

fn bar_text(api: &Api, now: u32, best: u32) {
    let p = pal();
    let line = Line::new().n(api, now).s(b" BEST ").n(api, best);
    text_right(api, 156, 2, line.as_bytes(), p.dim, p.bg, F6);
}
