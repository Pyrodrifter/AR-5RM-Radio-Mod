//! CANNONS: two of them on hills, yours and the radio's, and a wind that changes.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/angle.rs"]
mod angle;

const STEP: u32 = 200;
const F: i32 = 256;
const TOP: i16 = 27;
const AT: [i16; 2] = [14, 145];
const FIRE: i16 = 12;

pub type Hills = [u8; W as usize];

#[derive(Clone, Copy)]
pub struct Shell {
    pub x: i32,
    pub y: i32,
    vx: i32,
    vy: i32,
}

/// `up`: 0 is flat and 64 straight up. `hard`: 1 to 100.
pub fn fire(hills: &Hills, side: usize, up: u8, hard: i32) -> Shell {
    let x = AT[side] as i32;
    let y = hills[AT[side] as usize] as i32 - 7;
    let (c, n) = (angle::cos(up), angle::sin(up));
    let way = if side == 0 { 1 } else { -1 };
    Shell { x: x * F + way * c * 8, y: y * F - n * 8, vx: way * c * hard / 20, vy: -n * hard / 20 }
}

/// Where it hits, or None while it flies. Off the side it's gone.
pub fn fly(hills: &Hills, s: &mut Shell, wind: i32) -> Option<(i16, i16)> {
    s.vx += wind;
    s.vy += 30;
    // In two halves, so that it can't jump over a hilltop.
    for _ in 0..2 {
        s.x += s.vx / 2;
        s.y += s.vy / 2;
        let (x, y) = (s.x >> 8, s.y >> 8);
        if !(0..W as i32).contains(&x) {
            return Some((-100, 100));
        }
        if y >= hills[x as usize] as i32 {
            return Some((x as i16, y.min(H as i32 - 1) as i16));
        }
    }
    None
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    You,
    Radio(u32),
    Flying(usize),
    Burning(usize, u32),
    Over,
}

struct State {
    phase: Phase,
    hills: Hills,
    health: [i32; 2],
    up: [u8; 2],
    hard: [i32; 2],
    wind: i32,
    shell: Shell,
    hit: (i16, i16),
    drawn: (i16, i16),
    turns: u32,
    time: u32,
    rng: Rng,
    full: bool,
    news: bool,
}

const GONE: Shell = Shell { x: 0, y: 0, vx: 0, vy: 0 };
static mut STATE: State = State {
    phase: Phase::Ready, hills: [100; W as usize], health: [100; 2], up: [32; 2], hard: [60; 2], wind: 0, shell: GONE, hit: (0, 0),
    drawn: (0, 0), turns: 0, time: 0, rng: Rng::new(), full: true, news: true,
};

/// For the tests: the hills, the wind, your cannon, both healths, and if it's your turn.
#[allow(dead_code)]
pub fn now() -> (&'static Hills, i32, (u8, i32), [i32; 2], bool, bool) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    (&s.hills, s.wind, (s.up[0], s.hard[0]), s.health, s.phase == Phase::You, s.phase == Phase::Over)
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            s.rng.seed(api);
            fresh(s);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: kind @ (PRESS | REPEAT) } => match s.phase {
            Phase::Ready if kind == PRESS => (s.phase, s.full) = (Phase::You, true),
            Phase::Over if kind == PRESS && id == KEY_MENU => fresh(s),
            Phase::You => {
                let more = if kind == REPEAT { 3 } else { 1 };
                match id {
                    4 => s.up[0] = (s.up[0] + more as u8).min(63),
                    6 => s.up[0] = s.up[0].saturating_sub(more as u8).max(2),
                    2 | KEY_UP => s.hard[0] = (s.hard[0] + more).min(100),
                    8 | KEY_DOWN => s.hard[0] = (s.hard[0] - more).max(5),
                    5 | KEY_MENU if kind == PRESS => shoot(s, 0),
                    _ => return AppResult::Continue,
                }
                s.news = true;
            }
            _ => {}
        },
        AppEvent::Tick { dt_100us } if !matches!(s.phase, Phase::Ready | Phase::You | Phase::Over) => {
            s.time = (s.time + dt_100us).min(STEP * 3);
            while s.time >= STEP {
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
    let turns = [0; 3].map(|_| s.rng.below(256) as u8);
    for (x, h) in s.hills.iter_mut().enumerate() {
        let x = x as i32;
        // Three waves of different length on top of each other.
        let wave = |k: usize, long: i32, high: i32| angle::sin(((x * long / 16) as u8).wrapping_add(turns[k])) * high / 255;
        *h = (88 + wave(0, 20, 14) + wave(1, 43, 7) + wave(2, 95, 3)).clamp(56, 116) as u8;
    }
    // A level place for each cannon.
    for at in AT {
        let y = s.hills[at as usize];
        s.hills[at as usize - 8..at as usize + 9].fill(y);
    }
    (s.phase, s.health, s.up, s.hard, s.turns, s.full) = (Phase::Ready, [100; 2], [32; 2], [60; 2], 0, true);
    s.wind = s.rng.below(13) as i32 - 6;
}

fn shoot(s: &mut State, side: usize) {
    s.shell = fire(&s.hills, side, s.up[side], s.hard[side]);
    s.drawn = (-9, 0);
    s.phase = Phase::Flying(side);
}

/// The radio tries every way in its head, takes the best, and then its hand shakes.
fn think(s: &mut State) {
    let mut best = (i32::MAX, 32, 60);
    for up in [22, 28, 34, 40, 46, 52] {
        for hard in (24..=100).step_by(2) {
            let mut shell = fire(&s.hills, 1, up, hard);
            let mut hit = None;
            while hit.is_none() {
                hit = fly(&s.hills, &mut shell, s.wind);
            }
            let (x, y) = hit.unwrap_or((0, 0));
            let far = (x - AT[0]).abs() as i32 + (y - s.hills[AT[0] as usize] as i16).abs() as i32 / 2;
            if far < best.0 {
                best = (far, up, hard);
            }
        }
    }
    let shake = 9u32.saturating_sub(s.turns * 2).max(3);
    let mut off = |n: u32| s.rng.below(n * 2 + 1) as i32 - n as i32;
    s.up[1] = (best.1 as i32 + off(shake / 3)) as u8;
    s.hard[1] = (best.2 + off(shake)).clamp(5, 100);
}

fn step(s: &mut State) {
    match s.phase {
        Phase::Radio(1) => {
            think(s);
            shoot(s, 1);
            s.turns += 1;
        }
        Phase::Radio(t) => s.phase = Phase::Radio(t - 1),
        Phase::Flying(side) => {
            if let Some(hit) = fly(&s.hills, &mut s.shell, s.wind) {
                s.hit = hit;
                s.phase = Phase::Burning(side, 24);
            }
        }
        Phase::Burning(side, t) if t > 1 => {
            s.phase = Phase::Burning(side, t - 1);
        }
        Phase::Burning(side, _) => {
            let (x, y) = s.hit;
            for i in 0..2 {
                let (dx, dy) = ((x - AT[i]) as i32, y as i32 - s.hills[AT[i] as usize] as i32 + 3);
                let far = dx.abs().max(dy.abs()) + dx.abs().min(dy.abs()) / 2;
                s.health[i] = (s.health[i] - (56 - far * 3).max(0)).max(0);
            }
            // A round hole in the ground.
            for dx in -FIRE..=FIRE {
                if (0..W).contains(&(x + dx)) {
                    let mut deep = 0;
                    while deep * deep + dx * dx <= FIRE * FIRE {
                        deep += 1;
                    }
                    let h = &mut s.hills[(x + dx) as usize];
                    if (*h as i16) < y + deep && *h as i16 > y - deep - 20 {
                        *h = (y + deep).min(H - 6) as u8;
                    }
                }
            }
            s.full = true;
            s.phase = if s.health[0] == 0 || s.health[1] == 0 { Phase::Over } else if side == 0 { Phase::Radio(40) } else { Phase::You };
            if side == 1 {
                s.wind = s.rng.below(13) as i32 - 6;
            }
        }
        _ => {}
    }
}

fn cannon(api: &Api, s: &State, i: usize, color: u16) {
    let (x, y) = (AT[i], s.hills[AT[i] as usize] as i16);
    let way = if i == 0 { 1 } else { -1 };
    let (c, n) = ((angle::cos(s.up[i]) * 10 / 255) as i16, (angle::sin(s.up[i]) * 10 / 255) as i16);
    for d in 0..2 {
        (api.draw_line)(x + d, y - 6, x + d + way * c, y - 6 - n, color);
    }
    (api.fill_rect)(x - 6, y - 4, 13, 4, color);
    (api.fill_rect)(x - 3, y - 7, 7, 3, color);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let full = core::mem::replace(&mut s.full, false);
    if full {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"CANNONS", b"");
        for x in 0..W {
            let y = s.hills[x as usize] as i16;
            (api.fill_rect)(x, y, 1, (H - y) as u16, 0x2B85);
            (api.fill_rect)(x, y, 1, 2, p.ok);
        }
        for i in 0..2 {
            let x = if i == 0 { 8 } else { 102 };
            (api.fill_rect)(x, 16, 50, 4, p.card_hi);
            (api.fill_rect)(x, 16, s.health[i] as u16 / 2, 4, if s.health[i] > 40 { p.ok } else { p.alert });
        }
        // The wind: which way, and how hard.
        let n = s.wind.unsigned_abs() as u16 * 3;
        if n > 0 {
            let x = if s.wind > 0 { 80 } else { 80 - n as i16 };
            (api.fill_rect)(x, 18, n, 1, p.text);
            let (tip, back) = if s.wind > 0 { (80 + n as i16, -3) } else { (80 - n as i16, 3) };
            (api.draw_line)(tip, 18, tip + back, 15, p.text);
            (api.draw_line)(tip, 18, tip + back, 21, p.text);
        }
        cannon(api, s, 1, p.alert);
        s.news = true;
    }
    if core::mem::replace(&mut s.news, false) {
        // Yours, without what was there before.
        let y = s.hills[AT[0] as usize] as i16;
        (api.fill_rect)(0, y - 18, 28, 18, p.bg);
        cannon(api, s, 0, p.accent);
        (api.fill_rect)(0, 24, W as u16, 10, p.bg);
        let line = Line::new().n(api, s.up[0] as u32 * 45 / 32).s(b" UP  ").n(api, s.hard[0] as u32).s(b" HARD");
        text(api, 8, 24, line.as_bytes(), p.text, p.bg, F6);
    }
    match s.phase {
        Phase::Flying(_) => {
            let (x, y) = ((s.shell.x >> 8) as i16, (s.shell.y >> 8) as i16);
            // A thin trail stays until the next turn.
            let (a, b) = s.drawn;
            if b > TOP + 8 && a >= 0 {
                (api.fill_rect)(a, b, 2, 2, p.bg);
                (api.fill_rect)(a, b, 1, 1, p.dim);
            }
            s.drawn = (-9, 0);
            if (0..W - 1).contains(&x) && y > TOP + 8 {
                (api.fill_rect)(x, y, 2, 2, p.text);
                s.drawn = (x, y);
            }
        }
        Phase::Burning(_, t) if s.hit.0 >= 0 => {
            let r = (26 - t as i16).min(FIRE).min(t as i16 + 4);
            (api.draw_circle)(s.hit.0, s.hit.1, r as u16, if t & 4 != 0 { p.warn } else { p.alert }, true);
        }
        _ => {}
    }
    if full {
        match s.phase {
            Phase::Ready => panel(api, &[(b"4 AND 6 AIM", p.text), (b"ARROWS HOW HARD", p.text), (b"5 FIRE", p.text), (b"THE ARROW IS THE WIND", p.dim)]),
            Phase::Over => {
                let won = s.health[0] > 0;
                panel(api, &[(if won { b"YOU WIN" } else { b"THE RADIO WINS" }, if won { p.ok } else { p.warn }), (b"MENU AGAIN", p.dim)]);
            }
            _ => {}
        }
    }
}
