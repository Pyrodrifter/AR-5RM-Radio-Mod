//! MUNCHER: eat every dot in the maze. Four ghosts hunt you, until you eat a big one.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/clip.rs"]
mod clip;

const COLS: i16 = 20;
const ROWS: i16 = 13;
const T: i16 = 8;
const TOP: i16 = 15;
const STEP: u32 = 180;
const SCARE: u32 = 400;

/// The left half. The right one is its mirror. # wall, . dot, o big dot.
static HALF: [&[u8; 10]; ROWS as usize] = [
    b"##########", b"#o.......#", b"#.##.###.#", b"#.........", b"#.##.#.###", b"#....#....", b"##.#.#.###", b" ..#...###",
    b"##.#.#.###", b"#....#....", b"#.##.###.#", b"#o........", b"##########",
];

/// Where the ghosts wait, in the hall over the block in the middle.
const HOME: [(i16, i16); 4] = [(9, 5), (10, 5), (7, 5), (12, 5)];
const COLORS: [u16; 4] = [0xE8A3, 0xFD59, 0x4E9F, 0xFCC3];

#[derive(Clone, Copy, PartialEq)]
struct Walker {
    /// In dots.
    x: i16,
    y: i16,
    dir: Dir,
    /// Sixteenths of a step it still has.
    part: u8,
}

#[derive(Clone, Copy, PartialEq)]
enum Ghost {
    Wait(u32),
    Hunt,
    Scared,
    /// Only its eyes, on the way home.
    Eyes,
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    Play,
    Caught(u32),
    Over,
}

struct State {
    phase: Phase,
    /// Dots that are left: 1 small, 2 big.
    dots: [u8; (COLS * ROWS) as usize],
    left: u32,
    me: Walker,
    want: Dir,
    them: [(Walker, Ghost); 4],
    scared: u32,
    eaten: u32,
    lives: u8,
    level: u32,
    score: u32,
    time: u32,
    steps: u32,
    drawn: [(i16, i16); 5],
    rng: Rng,
    full: bool,
    news: bool,
}

const STILL: Walker = Walker { x: 9 * T, y: 9 * T, dir: Dir::Left, part: 0 };
static mut STATE: State = State {
    phase: Phase::Ready, dots: [0; (COLS * ROWS) as usize], left: 0, me: STILL, want: Dir::Left, them: [(STILL, Ghost::Hunt); 4], scared: 0,
    eaten: 0, lives: 3, level: 1, score: 0, time: 0, steps: 0, drawn: [(0, 0); 5], rng: Rng::new(), full: true, news: true,
};

/// Is there no wall? The hall in the middle row goes round the edge.
pub fn free(c: i16, r: i16) -> bool {
    if !(0..COLS).contains(&c) {
        return r == 7;
    }
    let c = if c < COLS / 2 { c } else { COLS - 1 - c };
    HALF[r as usize][c as usize] != b'#'
}

/// For the tests: you, the ghosts and if they're dangerous, the dots, the level, lives, points and if you play.
#[allow(dead_code)]
pub fn now() -> ((i16, i16), [(i16, i16, bool); 4], &'static [u8], u32, u8, u32, bool) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    let them = s.them.map(|(w, g)| (w.x, w.y, matches!(g, Ghost::Hunt | Ghost::Wait(_))));
    ((s.me.x, s.me.y), them, &s.dots, s.level, s.lives, s.score, s.phase == Phase::Play)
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
        AppEvent::Key { id, kind: PRESS } => match s.phase {
            Phase::Ready => {
                s.rng.seed(api);
                (s.phase, s.full) = (Phase::Play, true);
                s.want = Dir::of_key(id).unwrap_or(s.want);
            }
            Phase::Over if id == KEY_MENU => fresh(s),
            Phase::Over => {}
            _ => s.want = Dir::of_key(id).unwrap_or(s.want),
        },
        AppEvent::Tick { dt_100us } if matches!(s.phase, Phase::Play | Phase::Caught(_)) => {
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
    (s.lives, s.level, s.score, s.phase) = (3, 1, 0, Phase::Ready);
    fill(s);
}

fn fill(s: &mut State) {
    s.left = 0;
    for (i, dot) in s.dots.iter_mut().enumerate() {
        let c = i % COLS as usize;
        *dot = match HALF[i / COLS as usize][c.min(COLS as usize - 1 - c)] {
            b'.' => 1,
            b'o' => 2,
            _ => 0,
        };
        s.left += (*dot > 0) as u32;
    }
    places(s);
}

fn places(s: &mut State) {
    (s.me, s.want, s.scared, s.steps, s.full) = (STILL, Dir::Left, 0, 0, true);
    for (i, them) in s.them.iter_mut().enumerate() {
        let (c, r) = HOME[i];
        *them = (Walker { x: c * T, y: r * T, dir: Dir::Left, part: 0 }, Ghost::Wait(i as u32 * 150 + 1));
    }
}

fn ahead(c: i16, r: i16, d: Dir) -> bool {
    free(c + d.dx(), r + d.dy())
}

fn walk(w: &mut Walker) {
    w.x += w.dir.dx();
    w.y += w.dir.dy();
    if w.x <= -T {
        w.x += (COLS + 1) * T;
    } else if w.x >= COLS * T {
        w.x -= (COLS + 1) * T;
    }
}

/// On a place where it can turn.
fn even(w: &Walker) -> Option<(i16, i16)> {
    (w.x % T == 0 && w.y % T == 0).then(|| (w.x / T, w.y / T))
}

fn step(s: &mut State) {
    if let Phase::Caught(t) = s.phase {
        s.phase = Phase::Caught(t - 1);
        if t == 1 {
            s.lives -= 1;
            s.phase = if s.lives == 0 { Phase::Over } else { Phase::Play };
            if s.lives > 0 {
                places(s);
            }
            s.full = true;
        }
        return;
    }
    s.steps += 1;
    s.scared = s.scared.saturating_sub(1);
    if s.scared == 0 {
        s.eaten = 0;
    }
    // Turning back is always possible.
    if s.want == s.me.dir.opposite() {
        s.me.dir = s.want;
    }
    let mut go = true;
    if let Some((c, r)) = even(&s.me) {
        if (0..COLS).contains(&c) {
            let i = (r * COLS + c) as usize;
            let dot = core::mem::take(&mut s.dots[i]);
            if dot > 0 {
                s.score += if dot == 2 { 5 } else { 1 };
                s.left -= 1;
                s.news = true;
            }
            if dot == 2 {
                s.scared = SCARE.saturating_sub(s.level * 40).max(80);
                for (w, g) in &mut s.them {
                    if *g == Ghost::Hunt {
                        *g = Ghost::Scared;
                        w.dir = w.dir.opposite();
                    }
                }
            }
            if ahead(c, r, s.want) {
                s.me.dir = s.want;
            }
            go = ahead(c, r, s.me.dir);
        }
        if s.left == 0 {
            s.level += 1;
            fill(s);
            return;
        }
    }
    if go {
        walk(&mut s.me);
    }
    for i in 0..4 {
        ghost(s, i);
        let (w, g) = s.them[i];
        if (w.x - s.me.x).abs() < 6 && (w.y - s.me.y).abs() < 6 {
            match g {
                Ghost::Scared => {
                    s.them[i].1 = Ghost::Eyes;
                    s.eaten += 1;
                    s.score += 10 << s.eaten;
                    s.news = true;
                }
                Ghost::Hunt | Ghost::Wait(_) => {
                    (s.phase, s.full) = (Phase::Caught(60), true);
                    return;
                }
                Ghost::Eyes => {}
            }
        }
    }
}

fn ghost(s: &mut State, i: usize) {
    let (mut w, mut g) = s.them[i];
    if g == Ghost::Scared && s.scared == 0 {
        g = Ghost::Hunt;
    }
    if let Ghost::Wait(t) = g {
        s.them[i].1 = if t > 1 { Ghost::Wait(t - 1) } else { Ghost::Hunt };
        return;
    }
    w.part += match g {
        Ghost::Eyes => 32,
        Ghost::Scared => 8,
        _ => (10 + s.level.min(5)) as u8,
    };
    while w.part >= 16 {
        w.part -= 16;
        if let Some((c, r)) = even(&w) {
            if g == Ghost::Eyes && (c, r) == HOME[0] {
                g = Ghost::Hunt;
            }
            let me = (s.me.x / T, s.me.y / T);
            let front = (me.0 + s.me.dir.dx() * 3, me.1 + s.me.dir.dy() * 3);
            // Now and then they let you go, each to its corner.
            let rest = s.steps % 1300 < 300;
            let corner = [(18, 1), (1, 1), (18, 11), (1, 11)][i];
            let to = match (g, i) {
                (Ghost::Eyes, _) => HOME[0],
                _ if rest => corner,
                (_, 0) => me,
                (_, 1) => front,
                // One comes from behind, and one keeps away when it's close.
                (_, 2) => (me.0 * 2 - front.0, me.1 * 2 - front.1),
                _ => if (c - me.0).abs() + (r - me.1).abs() > 6 { me } else { corner },
            };
            let luck = g == Ghost::Scared || g == Ghost::Hunt && s.rng.below(8) == 0;
            let mut best = (i32::MAX, w.dir.opposite());
            for d in [Dir::Up, Dir::Left, Dir::Down, Dir::Right] {
                if d != w.dir.opposite() && ahead(c, r, d) {
                    let (x, y) = ((c + d.dx() - to.0) as i32, (r + d.dy() - to.1) as i32);
                    let far = if luck { s.rng.below(1000) as i32 } else { x * x + y * y };
                    if far < best.0 {
                        best = (far, d);
                    }
                }
            }
            w.dir = best.1;
        }
        walk(&mut w);
    }
    s.them[i] = (w, g);
}

fn place(api: &Api, s: &State, c: i16, r: i16) {
    if !(0..COLS).contains(&c) || !(0..ROWS).contains(&r) {
        return;
    }
    let p = pal();
    let (x, y) = (c * T, TOP + r * T);
    if !free(c, r) {
        (api.fill_rect)(x, y, T as u16, T as u16, p.card_hi);
        // A bright edge where the way is.
        for d in [Dir::Up, Dir::Left, Dir::Down, Dir::Right] {
            let (c, r) = (c + d.dx(), r + d.dy());
            if (0..COLS).contains(&c) && (0..ROWS).contains(&r) && free(c, r) {
                let (w, h) = if d.dx() == 0 { (T as u16, 1) } else { (1, T as u16) };
                (api.fill_rect)(x + (d.dx() > 0) as i16 * (T - 1), y + (d.dy() > 0) as i16 * (T - 1), w, h, p.accent);
            }
        }
        return;
    }
    (api.fill_rect)(x, y, T as u16, T as u16, p.bg);
    match s.dots[(r * COLS + c) as usize] {
        1 => (api.fill_rect)(x + 3, y + 3, 2, 2, p.text),
        2 => (api.fill_rect)(x + 1, y + 1, 6, 6, p.ok),
        _ => {}
    }
}

static BODY: [u16; 7] = [0x3800, 0x7C00, 0xFE00, 0xFE00, 0xFE00, 0x7C00, 0x3800];
static SHEET: [u16; 7] = [0x3800, 0x7C00, 0xFE00, 0xFE00, 0xFE00, 0xFE00, 0xAA00];

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let full = core::mem::replace(&mut s.full, false);
    if full || core::mem::replace(&mut s.news, false) {
        s.news = false;
        if full {
            (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        }
        title(api, b"MUNCHER", Num::new(api, s.score).as_bytes());
    }
    if full {
        for r in 0..ROWS {
            for c in 0..COLS {
                place(api, s, c, r);
            }
        }
        for i in 0..s.lives as i16 {
            clip::sprite(api, 0, 2 + i * 10, 120, &BODY, p.warn);
        }
        text_right(api, 158, 119, Line::new().s(b"LEVEL ").n(api, s.level).as_bytes(), p.dim, p.bg, F5);
    }
    // The places under where everybody was, then everybody.
    for (x, y) in s.drawn {
        for (dx, dy) in [(0, 0), (T - 1, 0), (0, T - 1)] {
            if (dx, dy) == (0, 0) || (dx > 0 && x % T != 0) || (dy > 0 && y % T != 0) {
                place(api, s, (x + dx).div_euclid(T), (y + dy).div_euclid(T));
            }
        }
    }
    let me = s.me;
    s.drawn[0] = (me.x, me.y);
    let caught = matches!(s.phase, Phase::Caught(_));
    clip::sprite(api, TOP, me.x, TOP + me.y, &BODY, if caught { p.alert } else { p.warn });
    if (me.x + me.y) & 4 != 0 {
        // The mouth.
        let (x, y) = (me.x + 2 + me.dir.dx() * 3, TOP + me.y + 2 + me.dir.dy() * 3);
        let (w, h) = if me.dir.dx() != 0 { (4, 3) } else { (3, 4) };
        clip::fill(api, TOP, x - (me.dir.dx() > 0) as i16, y - (me.dir.dy() > 0) as i16, w, h, p.bg);
    }
    for i in 0..4 {
        let (w, g) = s.them[i];
        s.drawn[i + 1] = (w.x, w.y);
        let y = TOP + w.y;
        let color = match g {
            // White at the end, as a warning.
            Ghost::Scared if s.scared < 80 && s.scared & 8 != 0 => p.text,
            Ghost::Scared => 0x32BF,
            _ => COLORS[i],
        };
        if g != Ghost::Eyes {
            clip::sprite(api, TOP, w.x, y, &SHEET, color);
        }
        let ink = if g == Ghost::Eyes { p.text } else { 0x0000 };
        clip::fill(api, TOP, w.x + 1 + w.dir.dx().max(0), y + 2, 2, 2, ink);
        clip::fill(api, TOP, w.x + 4 + w.dir.dx().max(0), y + 2, 2, 2, ink);
    }
    if full {
        match s.phase {
            Phase::Ready => panel(api, &[(b"EAT EVERY DOT", p.text), (b"GREEN ONES SCARE GHOSTS", p.ok), (b"2 4 6 8 STARTS", p.dim)]),
            Phase::Over => {
                let line = Line::new().n(api, s.score).s(b" POINTS");
                panel(api, &[(line.as_bytes(), p.warn), (b"MENU AGAIN", p.dim)]);
            }
            _ => {}
        }
    }
}
