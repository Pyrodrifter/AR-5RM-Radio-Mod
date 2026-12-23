//! FLAP: one key keeps the bird up. Get through the gaps.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/clip.rs"]
mod clip;
use clip::{fill, sprite};

const STEP: u32 = 160;
const F: i16 = 16;
const TOP: i16 = 15;
const X: i16 = 36;
const SIZE: (i16, i16) = (11, 8);
const WIDE: i16 = 16;
const N: usize = 3;
const APART: i16 = 62;
static BIRD: [[u16; 8]; 2] = [
    [0b0000111100000000, 0b0001110110000000, 0b1111111110000000, 0b1111111111100000, 0b0111111111000000, 0b0011111100000000, 0b0001111000000000, 0],
    [0b0000111100000000, 0b0001110110000000, 0b0011111110000000, 0b0111111111100000, 0b1111111111000000, 0b1111111100000000, 0b0111111000000000, 0b0011000000000000],
];

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    Play,
    Over,
}

struct State {
    phase: Phase,
    y: i16,
    speed: i16,
    /// Each pipe's left side and the top of its gap.
    pipes: [(i16, i16); N],
    score: u32,
    best: u32,
    was: i16,
    moved: i16,
    time: u32,
    rng: Rng,
    full: bool,
    count: bool,
}

static mut STATE: State = State {
    phase: Phase::Ready, y: 0, speed: 0, pipes: [(0, 0); N], score: 0, best: 0, was: 0, moved: 0, time: 0, rng: Rng::new(),
    full: true, count: false,
};

/// The gap gets smaller up to 20 pipes.
fn gap(score: u32) -> i16 {
    46 - score.min(20) as i16 / 2
}

/// For the tests: the bird's top, the top and size of the next gap, the score, and if it's over.
#[allow(dead_code)]
pub fn now() -> (i16, i16, i16, u32, bool) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    let next = s.pipes.iter().filter(|q| q.0 + WIDE > X).min_by_key(|q| q.0).unwrap();
    (s.y / F, next.1, gap(s.score), s.score, s.phase == Phase::Over)
}

/// For the tests: the leftmost pipe's left side.
#[allow(dead_code)]
pub fn left() -> i16 {
    unsafe { &*core::ptr::addr_of!(STATE) }.pipes.iter().map(|q| q.0).min().unwrap()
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
            Phase::Over => fresh(s),
            Phase::Ready => (s.phase, s.full, s.speed) = (Phase::Play, true, -34),
            Phase::Play => s.speed = -34,
        },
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
    (s.phase, s.y, s.speed, s.score) = (Phase::Ready, 60 * F, 0, 0);
    for i in 0..N {
        s.pipes[i] = (W + 10 + i as i16 * APART, hole(&mut s.rng));
    }
    (s.was, s.moved, s.time, s.full) = (60, 0, 0, true);
}

fn hole(rng: &mut Rng) -> i16 {
    TOP + 8 + rng.below((H - TOP - 16 - 46) as u32) as i16
}

fn step(s: &mut State) {
    s.speed = (s.speed + 2).min(48);
    s.y = (s.y + s.speed).max(TOP * F);
    s.moved += 1;
    let y = s.y / F;
    let tall = gap(s.score);
    let mut hit = y + SIZE.1 > H;
    for i in 0..N {
        s.pipes[i].0 -= 1;
        let (x, top) = s.pipes[i];
        if x < X + SIZE.0 - 1 && x + WIDE > X + 1 && (y + 1 < top || y + SIZE.1 - 1 > top + tall) {
            hit = true;
        }
        if x + WIDE == X {
            s.score += 1;
            s.best = s.best.max(s.score);
            s.count = true;
        }
        // Well past the edge, so its last bit has been wiped too.
        if x + WIDE <= -8 {
            s.pipes[i] = (x + APART * N as i16, hole(&mut s.rng));
        }
    }
    if hit {
        (s.phase, s.full) = (Phase::Over, true);
    }
}

fn pipe(api: &Api, x: i16, w: i16, hole: (i16, i16), color: u16) {
    fill(api, TOP, x, TOP, w, hole.0 - TOP, color);
    fill(api, TOP, x, hole.0 + hole.1, w, H - hole.0 - hole.1, color);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let y = (s.y / F).min(H - SIZE.1);
    let tall = gap(s.score);
    let full = core::mem::replace(&mut s.full, false);
    if full {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"FLAP", b"");
        s.count = true;
    } else if s.phase != Phase::Play || s.moved == 0 && y == s.was {
        return;
    }
    // A smaller gap is drawn whole, or old pipes would keep the old one.
    let whole = full || s.count;
    sprite(api, TOP, X, s.was, &[0xFFE0; 8], p.bg);
    for &(x, top) in &s.pipes {
        if whole {
            pipe(api, x, WIDE, (top, tall), p.ok);
        } else {
            pipe(api, x, s.moved, (top, tall), p.ok);
        }
        pipe(api, x + WIDE, s.moved, (top, tall), p.bg);
    }
    let color = if s.phase == Phase::Over { p.alert } else { p.accent };
    sprite(api, TOP, X, y, &BIRD[(s.speed > 0) as usize], color);
    (s.was, s.moved) = (y, 0);
    if core::mem::replace(&mut s.count, false) {
        let line = Line::new().n(api, s.score).s(b"  BEST ").n(api, s.best);
        text_right(api, 156, 2, line.as_bytes(), p.dim, p.bg, F6);
    }
    match s.phase {
        Phase::Ready => panel(api, &[(b"5 FLAPS", p.text), (b"GET THROUGH THE GAPS", p.dim), (b"5 STARTS", p.dim)]),
        Phase::Over => {
            let line = Line::new().s(b"PIPES ").n(api, s.score);
            panel(api, &[(line.as_bytes(), p.text), (b"5 AGAIN", p.dim)]);
        }
        Phase::Play => {}
    }
}
