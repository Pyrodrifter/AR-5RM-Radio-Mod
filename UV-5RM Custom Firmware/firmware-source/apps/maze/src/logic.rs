//! MAZE: a new maze every time, bigger with each level. Hold a key to keep walking.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const RIGHT: u8 = 1;
const DOWN: u8 = 2;
const SEEN: u8 = 4;
const TRAIL: u8 = 32;
/// Which way it was dug from: 0 up, 1 down, 2 left, 3 right.
const FROM: u8 = 3;
/// Cells across, down, and their size.
static SIZES: [(u8, u8, i16); 4] = [(13, 9, 12), (17, 12, 9), (22, 16, 7), (26, 18, 6)];
const MOST: usize = 26 * 18;
const TOP: i16 = 15;

/// The cell that way, if there is one.
fn beside(at: usize, way: u8, w: usize, n: usize) -> Option<usize> {
    match way {
        0 if at >= w => Some(at - w),
        1 if at + w < n => Some(at + w),
        2 if at % w > 0 => Some(at - 1),
        3 if at % w < w - 1 => Some(at + 1),
        _ => None,
    }
}

/// The cell that has the door, and which of its doors.
fn door(at: usize, to: usize) -> (usize, u8) {
    (at.min(to), if at.abs_diff(to) == 1 { RIGHT } else { DOWN })
}

/// Digs until every cell is reached, going back whenever it's stuck.
pub fn carve(rng: &mut Rng, cells: &mut [u8], w: usize) {
    for c in cells.iter_mut() {
        *c = 0;
    }
    cells[0] = SEEN;
    let mut at = 0;
    loop {
        // The first new cell, starting from a random side and going round either way.
        let (first, step) = (rng.below(4) as u8, if rng.below(2) == 0 { 1 } else { 3 });
        let new = (0..4).map(|k| (first + k * step) % 4).find_map(|way| {
            beside(at, way, w, cells.len()).filter(|&to| cells[to] & SEEN == 0).map(|to| (way, to))
        });
        if let Some((way, to)) = new {
            let (cell, side) = door(at, to);
            cells[cell] |= side;
            cells[to] |= SEEN | way << FROM;
            at = to;
        } else if at == 0 {
            return;
        } else if let Some(back) = beside(at, cells[at] >> FROM & 3 ^ 1, w, cells.len()) {
            at = back;
        }
    }
}

struct State {
    cells: [u8; MOST],
    w: usize,
    n: usize,
    size: i16,
    level: u32,
    at: usize,
    /// The key that's held, plus 1, and how long until it counts again.
    way: u8,
    wait: u32,
    time: u32,
    done: bool,
    rng: Rng,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State {
    cells: [0; MOST],
    w: 1,
    n: 1,
    size: 12,
    level: 0,
    at: 0,
    way: 0,
    wait: 0,
    time: 0,
    done: false,
    rng: Rng::new(),
    full: true,
    dirty: true,
};

fn state() -> &'static mut State {
    unsafe { &mut *core::ptr::addr_of_mut!(STATE) }
}

/// For the tests: the maze and its width, and where you are.
#[allow(dead_code)]
pub fn now() -> (&'static [u8], usize) {
    let s = state();
    (&s.cells[..s.n], s.w)
}

#[allow(dead_code)]
pub fn place() -> usize {
    state().at
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = state();
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            s.level = 0;
            next(api, s);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: KEY_MENU, kind: PRESS } if s.done => next(api, s),
        AppEvent::Key { id, kind: PRESS } if !s.done => {
            if let Some(d) = Dir::of_key(id) {
                s.way = d as u8 + 1;
                s.wait = 2_500;
                walk(api, s);
            }
        }
        AppEvent::Key { kind: RELEASE, .. } => s.way = 0,
        AppEvent::Tick { dt_100us } if !s.done => {
            s.time += dt_100us;
            if s.way > 0 {
                s.wait = s.wait.saturating_sub(dt_100us);
                if s.wait == 0 {
                    s.wait = 900;
                    walk(api, s);
                }
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn next(api: &Api, s: &mut State) {
    let (w, h, size) = SIZES[(s.level as usize).min(SIZES.len() - 1)];
    s.level += 1;
    (s.w, s.n, s.size) = (w as usize, w as usize * h as usize, size);
    s.rng.seed(api);
    carve(&mut s.rng, &mut s.cells[..s.n], s.w);
    (s.at, s.way, s.time, s.done, s.full) = (0, 0, 0, false, true);
}

fn walk(api: &Api, s: &mut State) {
    let Some(to) = beside(s.at, s.way - 1, s.w, s.n) else { return };
    let (cell, side) = door(s.at, to);
    if s.cells[cell] & side == 0 {
        return;
    }
    s.cells[s.at] |= TRAIL;
    dot(api, s, s.at, pal().card_hi);
    s.at = to;
    s.dirty = true;
    if to == s.n - 1 {
        s.done = true;
        s.way = 0;
    }
}

fn dot(api: &Api, s: &State, at: usize, color: u16) {
    let (x, y) = corner(s, at);
    (api.fill_rect)(x + 2, y + 2, s.size as u16 - 3, s.size as u16 - 3, color);
}

fn corner(s: &State, at: usize) -> (i16, i16) {
    let left = (W - s.w as i16 * s.size) / 2;
    (left + (at % s.w) as i16 * s.size, TOP + (at / s.w) as i16 * s.size)
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"MAZE", Line::new().s(b"LEVEL ").n(api, s.level).as_bytes());
        let (x, y) = corner(s, 0);
        let long = |cells: usize| cells as u16 * s.size as u16 + 1;
        (api.fill_rect)(x, y, long(s.w), 1, p.dim);
        (api.fill_rect)(x, y, 1, long(s.n / s.w), p.dim);
        for at in 0..s.n {
            let (x, y) = corner(s, at);
            if s.cells[at] & RIGHT == 0 {
                (api.fill_rect)(x + s.size, y, 1, long(1), p.dim);
            }
            if s.cells[at] & DOWN == 0 {
                (api.fill_rect)(x, y + s.size, long(1), 1, p.dim);
            }
        }
        dot(api, s, s.n - 1, p.ok);
        s.dirty = true;
    }
    if core::mem::replace(&mut s.dirty, false) {
        dot(api, s, s.at, p.accent);
        if s.done {
            let time = Line::new().s(b"OUT IN ").n(api, s.time / 10_000).s(b" SECONDS");
            panel(api, &[(time.as_bytes(), p.text), (b"MENU NEXT LEVEL", p.dim)]);
        }
    }
}
