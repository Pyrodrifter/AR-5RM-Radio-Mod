//! SKY SHIELD: rockets fall on six towns. Aim where one will be, and fire.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/clip.rs"]
mod clip;

const STEP: u32 = 250;
const TOP: i16 = 15;
const GROUND: i16 = 118;
/// Places are in 256ths of a dot.
const F: i32 = 256;
const ROCKETS: usize = 8;
const SHOTS: usize = 4;
const BIG: i16 = 12;

#[derive(Clone, Copy)]
struct Rocket {
    x: i32,
    y: i32,
    vx: i32,
    vy: i32,
    town: u8,
    on: bool,
}

#[derive(Clone, Copy)]
struct Shot {
    x: i16,
    y: i16,
    /// Steps until it's there, below 0, and then how long it burns.
    age: i16,
    on: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    Play,
    /// Between two waves.
    Rest(u32),
    Over,
}

struct State {
    phase: Phase,
    rockets: [Rocket; ROCKETS],
    shots: [Shot; SHOTS],
    towns: u8,
    aim: (i16, i16),
    wave: u32,
    /// Rockets that still come in this wave, and the time to the next.
    left: u32,
    wait: u32,
    score: u32,
    /// What's on the screen: each rocket's line, the cross and the circles.
    lines: [(i16, i16, i16, i16); ROCKETS],
    cross: (i16, i16),
    rings: [i16; SHOTS],
    held: Held,
    time: u32,
    rng: Rng,
    full: bool,
    news: bool,
}

const NO_ROCKET: Rocket = Rocket { x: 0, y: 0, vx: 0, vy: 0, town: 0, on: false };
const NO_SHOT: Shot = Shot { x: 0, y: 0, age: 0, on: false };
static mut STATE: State = State {
    phase: Phase::Ready, rockets: [NO_ROCKET; ROCKETS], shots: [NO_SHOT; SHOTS], towns: 63, aim: (80, 60), wave: 1, left: 0, wait: 0, score: 0,
    lines: [(0, 0, 0, 0); ROCKETS], cross: (80, 60), rings: [0; SHOTS], held: Held::new(), time: 0, rng: Rng::new(), full: true, news: false,
};

/// For the tests: the rockets (place, speed in 256ths), the aim, towns, wave, points, shots in the air, and if you play.
#[allow(dead_code)]
pub fn now() -> ([Option<[i32; 4]>; ROCKETS], (i16, i16), u32, u32, u32, usize, bool) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    (s.rockets.map(|r| r.on.then_some([r.x, r.y, r.vx, r.vy])), s.aim, s.towns.count_ones(), s.wave, s.score,
        s.shots.iter().filter(|x| x.on).count(), matches!(s.phase, Phase::Play | Phase::Rest(_)))
}

fn town_x(i: u8) -> i16 {
    // Three on each side of the gun.
    16 + i as i16 * 23 + if i > 2 { 13 } else { 0 }
}

/// Steps a shot needs to get there.
pub fn flight(x: i16, y: i16) -> i16 {
    ((x - 80).abs().max(GROUND - y) + (x - 80).abs().min(GROUND - y) / 2) / 7 + 1
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            fresh(s);
            (api.set_backlight_hold)(true);
        }
        AppEvent::Leave => (api.set_backlight_hold)(false),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind } => {
            s.held.update(id, kind);
            if kind == PRESS {
                match s.phase {
                    Phase::Ready => {
                        s.rng.seed(api);
                        (s.phase, s.full) = (Phase::Play, true);
                    }
                    Phase::Over if id == KEY_MENU => fresh(s),
                    Phase::Play if matches!(id, 5 | KEY_MENU | 0) => {
                        let (x, y) = s.aim;
                        if let Some(shot) = s.shots.iter_mut().find(|x| !x.on) {
                            *shot = Shot { x, y, age: -flight(x, y), on: true };
                        }
                    }
                    _ => {}
                }
            }
        }
        AppEvent::Tick { dt_100us } if matches!(s.phase, Phase::Play | Phase::Rest(_)) => {
            s.time = (s.time + dt_100us).min(STEP * 4);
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
    (s.phase, s.towns, s.aim, s.wave, s.score) = (Phase::Ready, 63, (80, 60), 1, 0);
    s.held.clear();
    wave(s);
}

fn wave(s: &mut State) {
    s.rockets = [NO_ROCKET; ROCKETS];
    s.shots = [NO_SHOT; SHOTS];
    s.rings = [0; SHOTS];
    (s.left, s.wait, s.full) = (6 + s.wave * 2, 20, true);
}

/// How large a shot's fire is.
fn ring(age: i16) -> i16 {
    if age < 0 { 0 } else { (age / 2 + 2).min(BIG).min((44 - age) / 2).max(0) }
}

fn step(s: &mut State) {
    if let Phase::Rest(t) = s.phase {
        s.phase = Phase::Rest(t - 1);
        if t == 1 {
            s.wave += 1;
            // Every second wave, people build a town again.
            if s.wave % 2 == 1 {
                s.towns |= !s.towns & (s.towns + 1) & 63;
            }
            s.phase = Phase::Play;
            wave(s);
        }
        return;
    }
    let on = |ids: [u8; 4]| ids.iter().any(|&k| s.held.has(k)) as i16;
    let dx = on([3, 6, 9, 6]) - on([1, 4, 7, 4]);
    let dy = on([7, 8, 9, KEY_DOWN]) - on([1, 2, 3, KEY_UP]);
    s.aim = ((s.aim.0 + dx * 3).clamp(6, W - 7), (s.aim.1 + dy * 3).clamp(TOP + 8, GROUND - 16));
    s.wait = s.wait.saturating_sub(1);
    if s.left > 0 && s.wait == 0 {
        if let Some(i) = s.rockets.iter().position(|r| !r.on) {
            let mut town = s.rng.below(6) as u8;
            while s.towns >> town & 1 == 0 {
                town = (town + 1) % 6;
            }
            let from = 8 + s.rng.below(W as u32 - 16) as i32;
            let vy = 80 + (s.wave.min(12) * 16 + s.rng.below(48)) as i32;
            let steps = (GROUND - TOP) as i32 * F / vy;
            s.rockets[i] = Rocket { x: from * F, y: (TOP + 1) as i32 * F, vx: (town_x(town) as i32 - from) * F / steps, vy, town, on: true };
            s.left -= 1;
            s.wait = 70 - s.wave.min(10) * 4 + s.rng.below(30);
        }
    }
    for shot in s.shots.iter_mut().filter(|x| x.on) {
        shot.age += 1;
        shot.on = shot.age < 42;
    }
    for r in s.rockets.iter_mut().filter(|r| r.on) {
        r.x += r.vx;
        r.y += r.vy;
        let (x, y) = (r.x / F, r.y / F);
        for shot in s.shots.iter().filter(|x| x.on && x.age >= 0) {
            let (dx, dy, far) = (x - shot.x as i32, y - shot.y as i32, ring(shot.age) as i32 + 1);
            if r.on && dx * dx + dy * dy <= far * far {
                r.on = false;
                s.score += 5;
                s.news = true;
            }
        }
        if r.on && y >= GROUND as i32 - 5 {
            r.on = false;
            s.towns &= !(1 << r.town);
            s.full = true;
        }
    }
    if s.towns == 0 {
        (s.phase, s.full) = (Phase::Over, true);
    } else if s.left == 0 && !s.rockets.iter().any(|r| r.on) && !s.shots.iter().any(|x| x.on) {
        s.score += s.towns.count_ones() * 10;
        (s.phase, s.full) = (Phase::Rest(80), true);
    }
}

fn cross(api: &Api, (x, y): (i16, i16), color: u16) {
    for (dx, dy, w, h) in [(-5, 0, 4, 1), (2, 0, 4, 1), (0, -5, 1, 4), (0, 2, 1, 4)] {
        clip::fill(api, TOP, x + dx, y + dy, w, h, color);
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let full = core::mem::replace(&mut s.full, false);
    // Nothing moves behind a message.
    if !full && s.phase != Phase::Play {
        return;
    }
    if full || core::mem::replace(&mut s.news, false) {
        s.news = false;
        if full {
            (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        }
        title(api, b"SKY SHIELD", Num::new(api, s.score).as_bytes());
    }
    if !full {
        for i in 0..ROCKETS {
            let (a, b, c, d) = s.lines[i];
            (api.draw_line)(a, b, c, d, p.bg);
        }
        cross(api, s.cross, p.bg);
    }
    for i in 0..SHOTS {
        let shot = s.shots[i];
        let r = if shot.on { ring(shot.age) } else { 0 };
        let was = if full { 0 } else { s.rings[i] };
        if r < was {
            (api.draw_circle)(shot.x, shot.y, was as u16, p.bg, true);
        }
        if r > 0 {
            (api.draw_circle)(shot.x, shot.y, r as u16, if shot.age & 4 != 0 { p.warn } else { p.text }, true);
        } else if shot.on {
            // Where it's going.
            (api.fill_rect)(shot.x - 1, shot.y - 1, 2, 2, p.warn);
        }
        s.rings[i] = r;
    }
    (api.fill_rect)(0, GROUND, W as u16, (H - GROUND) as u16, p.card_hi);
    (api.fill_rect)(75, GROUND - 5, 11, 5, p.accent);
    (api.fill_rect)(79, GROUND - 9, 3, 5, p.accent);
    for i in 0..6 {
        let x = town_x(i);
        if s.towns >> i & 1 != 0 {
            for (dx, h) in [(-7, 4), (-3, 8), (1, 6), (5, 3)] {
                (api.fill_rect)(x + dx, GROUND - h, 3, h as u16, p.ok);
            }
        } else if full {
            (api.fill_rect)(x - 6, GROUND - 1, 13, 1, p.dim);
        }
    }
    for i in 0..ROCKETS {
        let r = s.rockets[i];
        s.lines[i] = (0, TOP, 0, TOP);
        if r.on {
            let back = |k: i32| ((r.x - r.vx * k) / F, ((r.y - r.vy * k) / F).max(TOP as i32));
            let (tail, head) = (back(12), back(0));
            s.lines[i] = (tail.0 as i16, tail.1 as i16, head.0 as i16, head.1 as i16);
            (api.draw_line)(s.lines[i].0, s.lines[i].1, s.lines[i].2, s.lines[i].3, p.alert);
        }
    }
    cross(api, s.aim, p.text);
    s.cross = s.aim;
    if full {
        let line = Line::new().n(api, s.score).s(b" POINTS");
        let wave = Line::new().s(b"WAVE ").n(api, s.wave).s(b" IS OVER");
        let towns = Line::new().n(api, s.towns.count_ones()).s(b" TOWNS SAFE");
        match s.phase {
            Phase::Ready => panel(api, &[(b"SAVE THE TOWNS", p.text), (b"1-9 AIM, HOLD THEM", p.dim), (b"5 FIRE, AHEAD OF THEM", p.dim), (b"ANY KEY STARTS", p.text)]),
            Phase::Rest(_) => panel(api, &[(wave.as_bytes(), p.ok), (towns.as_bytes(), p.text)]),
            Phase::Over => panel(api, &[(b"ALL TOWNS ARE GONE", p.alert), (line.as_bytes(), p.text), (b"MENU AGAIN", p.dim)]),
            Phase::Play => {}
        }
    }
}
