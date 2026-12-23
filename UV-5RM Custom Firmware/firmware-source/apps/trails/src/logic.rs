//! LIGHT TRAILS: both riders leave a wall behind them. Last one riding wins the round; five
//! rounds win.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

/// Cells of two dots.
const COLS: i16 = 78;
const ROWS: i16 = 55;
const LEFT: i16 = 2;
const TOP: i16 = 16;
const STEP: u32 = 550;
const TO_WIN: u32 = 5;
/// How much room the radio looks for.
const ROOM: usize = 700;
const WAYS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    Play,
    Crash,
}

type At = (i16, i16);

struct State {
    phase: Phase,
    /// A bit for every cell with a wall.
    walls: [u32; (COLS * ROWS) as usize / 32 + 1],
    todo: [At; ROOM],
    at: [At; 2],
    way: [Dir; 2],
    /// The key that's pressed, for the next step.
    next: Dir,
    score: [u32; 2],
    /// Who won the round: 0 you, 1 the radio, 2 nobody.
    won: usize,
    time: u32,
    rng: Rng,
    full: bool,
    moved: bool,
}

static mut STATE: State = State {
    phase: Phase::Ready, walls: [0; (COLS * ROWS) as usize / 32 + 1], todo: [(0, 0); ROOM], at: [(0, 0); 2], way: [Dir::Up; 2], next: Dir::Up,
    score: [0; 2], won: 2, time: 0, rng: Rng::new(), full: true, moved: false,
};

/// For the tests: where you are, your way, the scores, and if you're riding.
#[allow(dead_code)]
pub fn now() -> (At, Dir, [u32; 2], bool) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    (s.at[0], s.way[0], s.score, s.phase == Phase::Play)
}

#[allow(dead_code)]
pub fn free(at: At) -> bool {
    !wall(unsafe { &*core::ptr::addr_of!(STATE) }, at)
}

fn wall(s: &State, (x, y): At) -> bool {
    if !(0..COLS).contains(&x) || !(0..ROWS).contains(&y) {
        return true;
    }
    let i = (y * COLS + x) as usize;
    s.walls[i / 32] >> (i % 32) & 1 != 0
}

fn ahead(at: At, d: Dir, by: i16) -> At {
    (at.0 + d.dx() * by, at.1 + d.dy() * by)
}

/// Free cells in front, up to `most`.
fn run(s: &State, at: At, d: Dir, most: i16) -> i16 {
    (1..=most).take_while(|&k| !wall(s, ahead(at, d, k))).count() as i16
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            s.rng.seed(api);
            s.score = [0; 2];
            fresh(s);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS } => match s.phase {
            Phase::Ready => (s.phase, s.full) = (Phase::Play, true),
            Phase::Crash if matches!(id, KEY_MENU | 5) => {
                if s.score.contains(&TO_WIN) {
                    s.score = [0; 2];
                }
                fresh(s);
                s.phase = Phase::Play;
            }
            Phase::Play => {
                if let Some(d) = Dir::of_key(id).filter(|d| d.opposite() != s.way[0]) {
                    s.next = d;
                }
            }
            _ => {}
        },
        AppEvent::Tick { dt_100us } if s.phase == Phase::Play => {
            s.time += dt_100us;
            if s.time >= STEP {
                s.time = 0;
                step(s);
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn fresh(s: &mut State) {
    s.walls.fill(0);
    s.at = [(14, ROWS / 2), (COLS - 15, ROWS / 2)];
    s.way = [Dir::Right, Dir::Left];
    (s.next, s.phase, s.time, s.full) = (Dir::Right, Phase::Ready, 0, true);
    for i in 0..2 {
        build(s, i);
    }
}

fn build(s: &mut State, i: usize) {
    mark(s, s.at[i]);
}

/// Makes a free cell a wall, or the other way round.
fn mark(s: &mut State, at: At) {
    let c = (at.1 * COLS + at.0) as usize;
    s.walls[c / 32] ^= 1 << (c % 32);
}

/// Cells it can still get to from here, up to `ROOM`.
fn space(s: &mut State, from: At) -> i16 {
    if wall(s, from) {
        return 0;
    }
    // Cells it has counted become walls until the end.
    let mut n = 1;
    let mut done = 0;
    s.todo[0] = from;
    mark(s, from);
    while done < n && n < ROOM {
        let at = s.todo[done];
        done += 1;
        for d in WAYS {
            let to = ahead(at, d, 1);
            if n < ROOM && !wall(s, to) {
                mark(s, to);
                s.todo[n] = to;
                n += 1;
            }
        }
    }
    for i in 0..n {
        mark(s, s.todo[i]);
    }
    n as i16
}

/// Goes where the most room is left. If that's the same, it likes long straight ways, with
/// space to both sides, and to come towards you.
fn think(s: &mut State) -> Dir {
    let (at, now) = (s.at[1], s.way[1]);
    let (mut best, mut most) = (now, -1);
    for d in WAYS {
        let far = run(s, at, d, 24);
        if d == now.opposite() || far == 0 {
            continue;
        }
        let mut value = far * 2 + space(s, ahead(at, d, 1)) * 8;
        for side in WAYS.into_iter().filter(|w| *w != d && *w != d.opposite()) {
            value += run(s, ahead(at, d, 1), side, 16) + run(s, ahead(at, d, far.min(6)), side, 16);
        }
        let (dx, dy) = (s.at[0].0 - at.0, s.at[0].1 - at.1);
        if dx * d.dx() + dy * d.dy() > 0 {
            value += 14;
        }
        if d == now {
            value += 22;
        }
        value += s.rng.below(12) as i16;
        if value > most {
            (best, most) = (d, value);
        }
    }
    best
}

fn step(s: &mut State) {
    s.way = [s.next, think(s)];
    let to = [ahead(s.at[0], s.way[0], 1), ahead(s.at[1], s.way[1], 1)];
    let out = [wall(s, to[0]) || to[0] == to[1], wall(s, to[1]) || to[0] == to[1]];
    if out[0] || out[1] {
        s.won = if out[0] && out[1] { 2 } else { out[0] as usize };
        if s.won < 2 {
            s.score[s.won] += 1;
        }
        (s.phase, s.full) = (Phase::Crash, true);
        return;
    }
    s.at = to;
    build(s, 0);
    build(s, 1);
    s.moved = true;
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let cell = |at: At, color: u16| (api.fill_rect)(LEFT + at.0 * 2, TOP + at.1 * 2, 2, 2, color);
    if core::mem::replace(&mut s.full, false) {
        if s.phase != Phase::Crash {
            (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
            for (x, y, w, h) in [(0, TOP - 2, 160, 1), (0, H - 1, 160, 1), (0, TOP - 2, 1, 114), (159, TOP - 2, 1, 114)] {
                (api.fill_rect)(x, y, w, h, p.line);
            }
            s.moved = true;
        }
        title(api, b"LIGHT TRAILS", Line::new().n(api, s.score[0]).s(b" - ").n(api, s.score[1]).as_bytes());
        match s.phase {
            Phase::Ready => panel(api, &[(b"DON'T HIT A TRAIL", p.text), (b"2 4 6 8 TURN", p.dim), (b"ANY KEY STARTS", p.dim)]),
            Phase::Crash => {
                let last = s.score.contains(&TO_WIN);
                let line: &[u8] = match (s.won, last) {
                    (0, true) => b"YOU WIN THE GAME",
                    (1, true) => b"THE RADIO WINS THE GAME",
                    (0, _) => b"YOUR ROUND",
                    (1, _) => b"THE RADIO'S ROUND",
                    _ => b"BOTH CRASHED",
                };
                let color = [p.ok, p.warn, p.text][s.won];
                panel(api, &[(line, color), (b"MENU GO ON", p.dim)]);
            }
            Phase::Play => {}
        }
    }
    if core::mem::replace(&mut s.moved, false) && s.phase == Phase::Play {
        cell(s.at[0], p.accent);
        cell(s.at[1], p.ok);
    }
}
