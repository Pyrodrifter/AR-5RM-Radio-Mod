//! MINI GOLF: nine holes with walls, sand and water. Aim, choose how hard, and putt.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/angle.rs"]
mod angle;

const STEP: u32 = 100;
/// Places and speeds are in 4096ths of a dot.
const F: i32 = 4096;
const TOP: i16 = 15;
const LOW: i16 = 116;
const HARDEST: u8 = 12;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Wall,
    Sand,
    Water,
}
use Kind::*;

type Piece = (i16, i16, i16, i16, Kind);

pub struct Hole {
    tee: (i16, i16),
    cup: (i16, i16),
    pub par: u8,
    pieces: &'static [Piece],
}

pub static HOLES: [Hole; 9] = [
    Hole { tee: (20, 66), cup: (140, 66), par: 2, pieces: &[] },
    Hole { tee: (24, 40), cup: (136, 40), par: 3, pieces: &[(76, 15, 8, 62, Wall)] },
    Hole { tee: (24, 30), cup: (140, 92), par: 3, pieces: &[(50, 15, 110, 50, Wall)] },
    Hole { tee: (20, 100), cup: (138, 32), par: 3, pieces: &[(60, 15, 40, 101, Sand)] },
    Hole { tee: (20, 30), cup: (138, 100), par: 3, pieces: &[(50, 15, 8, 70, Wall), (100, 46, 8, 70, Wall)] },
    Hole { tee: (20, 66), cup: (122, 66), par: 3, pieces: &[(100, 44, 6, 44, Wall), (100, 44, 40, 6, Wall), (100, 82, 40, 6, Wall)] },
    Hole { tee: (18, 66), cup: (142, 66), par: 3, pieces: &[(50, 40, 12, 12, Wall), (50, 80, 12, 12, Wall), (80, 25, 12, 12, Wall),
        (80, 60, 12, 12, Wall), (80, 95, 12, 12, Wall), (110, 40, 12, 12, Wall), (110, 80, 12, 12, Wall)] },
    Hole { tee: (24, 66), cup: (136, 66), par: 3, pieces: &[(48, 38, 64, 56, Water), (72, 15, 8, 8, Wall), (72, 108, 8, 8, Wall)] },
    Hole { tee: (16, 30), cup: (142, 100), par: 5, pieces: &[(32, 15, 6, 78, Wall), (62, 40, 6, 76, Wall), (92, 15, 6, 78, Wall),
        (122, 40, 6, 76, Wall), (99, 95, 22, 21, Sand)] },
];

#[derive(Clone, Copy)]
pub struct Ball {
    pub x: i32,
    pub y: i32,
    vx: i32,
    vy: i32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Now {
    Rolls,
    Stopped,
    Wet,
    In,
}

fn on(h: &Hole, x: i32, y: i32, kind: Kind, more: i32) -> bool {
    h.pieces.iter().any(|&(a, b, w, t, k)| {
        let (a, b, w, t) = (a as i32, b as i32, w as i32, t as i32);
        k == kind && x > (a - more) * F && x < (a + w + more) * F && y > (b - more) * F && y < (b + t + more) * F
    })
}

/// The ball is two dots from its middle to its edge.
fn wall(h: &Hole, x: i32, y: i32) -> bool {
    x < 4 * F || x > (W as i32 - 5) * F || y < (TOP as i32 + 4) * F || y > (LOW as i32 - 4) * F || on(h, x, y, Wall, 2)
}

pub fn tee(h: &Hole) -> Ball {
    Ball { x: h.tee.0 as i32 * F, y: h.tee.1 as i32 * F, vx: 0, vy: 0 }
}

pub fn putt(b: &mut Ball, dir: u8, hard: u8) {
    let v = hard as i32 * 65;
    (b.vx, b.vy) = (angle::cos(dir) * v / 16, angle::sin(dir) * v / 16);
}

pub fn roll(h: &Hole, b: &mut Ball) -> Now {
    if wall(h, b.x + b.vx, b.y) {
        b.vx = -b.vx * 3 / 4;
    } else {
        b.x += b.vx;
    }
    if wall(h, b.x, b.y + b.vy) {
        b.vy = -b.vy * 3 / 4;
    } else {
        b.y += b.vy;
    }
    let slow = if on(h, b.x, b.y, Sand, 0) { 14 } else { 64 };
    b.vx -= b.vx / slow;
    b.vy -= b.vy / slow;
    let speed = b.vx.abs() + b.vy.abs();
    let (dx, dy) = ((b.x - h.cup.0 as i32 * F) / 64, (b.y - h.cup.1 as i32 * F) / 64);
    // Too fast jumps over it.
    if speed < F * 7 / 4 && dx.abs() < 512 && dy.abs() < 512 && dx * dx + dy * dy < 256 * 256 {
        return Now::In;
    }
    if on(h, b.x, b.y, Water, -1) {
        return Now::Wet;
    }
    if speed < 260 { Now::Stopped } else { Now::Rolls }
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    Aim,
    Roll,
    /// In the hole.
    Done,
    Over,
}

struct State {
    phase: Phase,
    hole: usize,
    ball: Ball,
    from: Ball,
    dir: u8,
    hard: u8,
    putts: u8,
    all: [u8; 9],
    wet: bool,
    held: Held,
    /// How long a key to turn is down.
    turning: u32,
    time: u32,
    drawn: (i16, i16),
    dots: Option<u8>,
    full: bool,
    news: bool,
}

const REST: Ball = Ball { x: 0, y: 0, vx: 0, vy: 0 };
static mut STATE: State = State {
    phase: Phase::Ready, hole: 0, ball: REST, from: REST, dir: 0, hard: 5, putts: 0, all: [0; 9], wet: false, held: Held::new(), turning: 0,
    time: 0, drawn: (0, 0), dots: None, full: true, news: true,
};

/// For the tests: the hole, the ball, the direction, how hard, putts, and if it's your turn.
#[allow(dead_code)]
pub fn now() -> (usize, Ball, u8, u8, u8, bool) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    (s.hole, s.ball, s.dir, s.hard, s.putts, s.phase == Phase::Aim)
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.all = [0; 9];
            hole(s, 0);
            s.phase = Phase::Ready;
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind } => {
            s.held.update(id, kind);
            match (s.phase, id) {
                (Phase::Ready, _) if kind == PRESS => (s.phase, s.full) = (Phase::Aim, true),
                (Phase::Aim, 4 | 6) if kind == PRESS => {
                    s.dir = if id == 4 { s.dir.wrapping_sub(1) } else { s.dir.wrapping_add(1) };
                    (s.turning, s.news) = (0, true);
                }
                (Phase::Aim, KEY_UP | 2) if matches!(kind, PRESS | REPEAT) => (s.hard, s.news) = ((s.hard + 1).min(HARDEST), true),
                (Phase::Aim, KEY_DOWN | 8) if matches!(kind, PRESS | REPEAT) => (s.hard, s.news) = ((s.hard - 1).max(1), true),
                (Phase::Aim, 5) if kind == PRESS => {
                    s.from = s.ball;
                    putt(&mut s.ball, s.dir, s.hard);
                    s.putts += 1;
                    (s.phase, s.time, s.wet, s.news) = (Phase::Roll, 0, false, true);
                }
                (Phase::Done, _) if kind == PRESS => {
                    if s.hole == 8 {
                        (s.phase, s.full) = (Phase::Over, true);
                    } else {
                        hole(s, s.hole + 1);
                    }
                }
                (Phase::Over, KEY_MENU) if kind == PRESS => {
                    s.all = [0; 9];
                    hole(s, 0);
                }
                _ => {}
            }
        }
        AppEvent::Tick { dt_100us } if s.phase == Phase::Aim => {
            let way = s.held.has(6) as i32 - s.held.has(4) as i32;
            if way != 0 {
                s.turning += dt_100us;
                // After a moment it goes on by itself.
                while s.turning > 4_000 {
                    s.turning -= 220;
                    s.dir = s.dir.wrapping_add(way as u8);
                    s.news = true;
                }
            }
        }
        AppEvent::Tick { dt_100us } if s.phase == Phase::Roll => {
            s.time = (s.time + dt_100us).min(STEP * 6);
            while s.time >= STEP && s.phase == Phase::Roll {
                s.time -= STEP;
                match roll(&HOLES[s.hole], &mut s.ball) {
                    Now::Rolls => {}
                    Now::Stopped => (s.phase, s.news) = (Phase::Aim, true),
                    Now::Wet => {
                        // Back to where it was, and one more putt.
                        s.ball = s.from;
                        s.putts += 1;
                        (s.phase, s.wet, s.news) = (Phase::Aim, true, true);
                    }
                    Now::In => {
                        s.all[s.hole] = s.putts;
                        (s.phase, s.full) = (Phase::Done, true);
                    }
                }
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn hole(s: &mut State, n: usize) {
    s.hole = n;
    s.ball = tee(&HOLES[n]);
    (s.phase, s.dir, s.putts, s.wet, s.full) = (Phase::Aim, 0, 0, false, true);
    s.held.clear();
}

/// What's on the field there, without the ball.
fn ground(h: &Hole, x: i16, y: i16) -> u16 {
    let p = pal();
    if y >= LOW - 1 || x < 2 || x >= W - 2 || y < TOP + 2 || y >= LOW - 2 {
        return p.line;
    }
    let (dx, dy) = (x - h.cup.0, y - h.cup.1);
    if dx * dx + dy * dy <= 16 {
        return 0x0000;
    }
    for &(a, b, w, t, kind) in h.pieces {
        if x >= a && x < a + w && y >= b && y < b + t {
            return match kind {
                Wall => p.line,
                Sand => 0xCD8D,
                Water => 0x1B76,
            };
        }
    }
    0x1BC6
}

/// The dots that show the way, from the ball.
fn way(s: &State, dir: u8, i: i32) -> (i16, i16) {
    let far = 7 + i * 7;
    ((s.ball.x / F + angle::cos(dir) * far / 255) as i16, (s.ball.y / F + angle::sin(dir) * far / 255) as i16)
}

fn field(api: &Api, h: &Hole, x: i16, y: i16, size: i16) {
    for i in 0..size * size {
        let (x, y) = (x + i % size, y + i / size);
        if x >= 0 && x < W && y >= TOP && y < LOW {
            (api.fill_rect)(x, y, 1, 1, ground(h, x, y));
        }
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let h = &HOLES[s.hole];
    let full = core::mem::replace(&mut s.full, false);
    if full {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"MINI GOLF", Line::new().s(b"HOLE ").n(api, s.hole as u32 + 1).as_bytes());
        if s.phase == Phase::Over {
            return results(api, s);
        }
        (api.fill_rect)(0, TOP, W as u16, (LOW - TOP) as u16, p.line);
        (api.fill_rect)(2, TOP + 2, W as u16 - 4, (LOW - TOP - 4) as u16, 0x1BC6);
        for &(x, y, w, t, kind) in h.pieces {
            let color = match kind {
                Wall => p.line,
                Sand => 0xCD8D,
                Water => 0x1B76,
            };
            (api.fill_rect)(x, y, w as u16, t as u16, color);
        }
        (api.draw_circle)(h.cup.0, h.cup.1, 4, 0x0000, true);
        s.dots = None;
        s.news = true;
    }
    let at = ((s.ball.x / F) as i16 - 2, (s.ball.y / F) as i16 - 2);
    let news = core::mem::replace(&mut s.news, false);
    if news || at != s.drawn {
        // First what was there: the old dots, seen from the old ball.
        if let Some(dir) = s.dots.take() {
            let ball = s.ball;
            (s.ball.x, s.ball.y) = ((s.drawn.0 as i32 + 2) * F, (s.drawn.1 as i32 + 2) * F);
            for i in 0..5 {
                let (x, y) = way(s, dir, i);
                field(api, h, x, y, 2);
            }
            s.ball = ball;
        }
        if !full {
            field(api, h, s.drawn.0, s.drawn.1, 5);
        }
        if s.phase != Phase::Done {
            (api.fill_rect)(at.0 + 1, at.1, 3, 5, 0xFFFF);
            (api.fill_rect)(at.0, at.1 + 1, 5, 3, 0xFFFF);
        }
        if matches!(s.phase, Phase::Aim | Phase::Ready) {
            // Seen from the middle of a dot, so that they can be found again.
            let ball = s.ball;
            (s.ball.x, s.ball.y) = ((at.0 as i32 + 2) * F, (at.1 as i32 + 2) * F);
            for i in 0..5 {
                let (x, y) = way(s, s.dir, i);
                if x > 1 && x < W - 3 && y > TOP + 1 && y < LOW - 3 {
                    (api.fill_rect)(x, y, 2, 2, 0xFFFF);
                }
            }
            s.ball = ball;
            s.dots = Some(s.dir);
        }
        s.drawn = at;
    }
    if news {
        (api.fill_rect)(0, LOW, W as u16, (H - LOW) as u16, p.bg);
        let line = Line::new().s(b"PAR ").n(api, h.par as u32).s(b"  PUTT ").n(api, s.putts as u32 + (s.phase == Phase::Aim) as u32);
        text(api, 4, 118, if s.wet { b"SPLASH! +1" } else { line.as_bytes() }, if s.wet { p.alert } else { p.text }, p.bg, F6);
        for i in 0..HARDEST as i16 {
            (api.fill_rect)(96 + i * 5, 119, 4, 7, if i < s.hard as i16 { p.accent } else { p.card_hi });
        }
    }
    if full {
        match s.phase {
            Phase::Ready => panel(api, &[(b"4 AND 6 TURN", p.text), (b"ARROWS HOW HARD", p.text), (b"5 PUTT", p.text), (b"ANY KEY STARTS", p.dim)]),
            Phase::Done => {
                let (n, par) = (s.putts, h.par);
                let word: &[u8] = if n == 1 { b"HOLE IN ONE!" } else if n < par { b"UNDER PAR!" } else if n == par { b"PAR" } else { b"IT'S IN" };
                let line = Line::new().n(api, n as u32).s(if n == 1 { b" PUTT" } else { b" PUTTS" });
                panel(api, &[(word, if n <= par { p.ok } else { p.text }), (line.as_bytes(), p.text), (b"ANY KEY", p.dim)]);
            }
            _ => {}
        }
    }
}

fn results(api: &Api, s: &State) {
    let p = pal();
    let (mut sum, mut pars) = (0, 0);
    for i in 0..9 {
        let (n, par) = (s.all[i] as u32, HOLES[i].par as u32);
        sum += n;
        pars += par;
        let x = 14 + i as i16 * 15;
        for (y, v, color) in [(24, i as u32 + 1, p.dim), (38, par, p.dim), (52, n, if n <= par { p.ok } else { p.text })] {
            text_center(api, x + 6, y, Num::new(api, v).as_bytes(), color, p.bg, F6);
        }
    }
    text_center(api, W / 2, 72, Line::new().n(api, sum).s(b" PUTTS").as_bytes(), if sum <= pars { p.ok } else { p.text }, p.bg, F9);
    text_center(api, W / 2, 94, Line::new().s(b"PAR IS ").n(api, pars).as_bytes(), p.dim, p.bg, F6);
    text_center(api, W / 2, 114, b"MENU AGAIN", p.dim, p.bg, F6);
}
