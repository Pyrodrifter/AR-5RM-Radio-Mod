//! GEMS: swap two neighbors to get three or more alike in a row. Forty swaps.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/clip.rs"]
mod clip;

const N: usize = 8;
const CELL: i16 = 14;
const TOP: i16 = 15;
const SWAPS: u32 = 40;

pub type Board = [u8; N * N];

/// A shape and a color for each, so that they differ in both.
static SHAPES: [[u16; 10]; 6] = [
    [0x3F00, 0x7F80, 0xFFC0, 0xFFC0, 0xFFC0, 0xFFC0, 0xFFC0, 0xFFC0, 0x7F80, 0x3F00],
    [0x0C00, 0x1E00, 0x3F00, 0x7F80, 0xFFC0, 0xFFC0, 0x7F80, 0x3F00, 0x1E00, 0x0C00],
    [0xFFC0, 0xFFC0, 0xFFC0, 0xFFC0, 0xFFC0, 0xFFC0, 0xFFC0, 0xFFC0, 0xFFC0, 0xFFC0],
    [0x0C00, 0x0C00, 0x1E00, 0x1E00, 0x3F00, 0x3F00, 0x7F80, 0x7F80, 0xFFC0, 0xFFC0],
    [0x0C00, 0x0C00, 0x0C00, 0xFFC0, 0xFFC0, 0xFFC0, 0xFFC0, 0x0C00, 0x0C00, 0x0C00],
    [0xFFC0, 0xFFC0, 0x7F80, 0x3F00, 0x1E00, 0x1E00, 0x3F00, 0x7F80, 0xFFC0, 0xFFC0],
];
static COLORS: [u16; 6] = [0xF904, 0x2DBF, 0x3E8A, 0xFE60, 0xFFFF, 0xC41F];

/// Marks everything that lies three or more in a row, and counts it.
pub fn alike(b: &Board, marks: &mut [bool; N * N]) -> u32 {
    *marks = [false; N * N];
    for i in 0..N * N {
        for (step, room) in [(1, i % N < N - 2), (N, i / N < N - 2)] {
            if room && b[i] != 0 && b[i] == b[i + step] && b[i] == b[i + 2 * step] {
                for k in 0..3 {
                    marks[i + k * step] = true;
                }
            }
        }
    }
    marks.iter().filter(|&&m| m).count() as u32
}

/// Is there a swap that gives something?
pub fn any(b: &mut Board) -> bool {
    let mut marks = [false; N * N];
    for i in 0..N * N {
        for (step, room) in [(1, i % N < N - 1), (N, i / N < N - 1)] {
            if room {
                b.swap(i, i + step);
                let n = alike(b, &mut marks);
                b.swap(i, i + step);
                if n > 0 {
                    return true;
                }
            }
        }
    }
    false
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    Wait,
    /// Two were swapped. If it gave nothing, they go back.
    Back(usize, usize),
    /// Those that are alike blink.
    Blink,
    Fall,
    Over,
}

struct State {
    phase: Phase,
    board: Board,
    marks: [bool; N * N],
    at: usize,
    held: bool,
    swaps: u32,
    score: u32,
    best: u32,
    /// How many falls one swap set off.
    chain: u32,
    timer: u32,
    seen: [u8; N * N],
    rng: Rng,
    full: bool,
    news: bool,
}

static mut STATE: State = State {
    phase: Phase::Ready, board: [0; N * N], marks: [false; N * N], at: 0, held: false, swaps: 0, score: 0, best: 0, chain: 0, timer: 0,
    seen: [0; N * N], rng: Rng::new(), full: true, news: true,
};

/// For the tests: the board, the cursor, the swaps left, the points, and if it waits for you.
#[allow(dead_code)]
pub fn now() -> (&'static mut Board, usize, u32, u32, bool, bool) {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    (&mut s.board, s.at, s.swaps, s.score, s.phase == Phase::Wait, s.phase == Phase::Over)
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
        AppEvent::Key { id, kind: kind @ (PRESS | REPEAT) } => match s.phase {
            Phase::Ready if kind == PRESS => (s.phase, s.full) = (Phase::Wait, true),
            Phase::Over if id == KEY_MENU && kind == PRESS => fresh(s),
            Phase::Wait => key(s, id, kind),
            _ => {}
        },
        AppEvent::Tick { dt_100us } if s.timer > 0 => {
            s.timer = s.timer.saturating_sub(dt_100us);
            if s.timer == 0 {
                go(s);
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn fresh(s: &mut State) {
    mix(s);
    (s.phase, s.at, s.held, s.swaps, s.score, s.timer, s.full) = (Phase::Ready, 27, false, SWAPS, 0, 0, true);
}

/// A new board with nothing alike in a row yet, and something to do.
fn mix(s: &mut State) {
    loop {
        for i in 0..N * N {
            loop {
                let v = s.rng.below(6) as u8 + 1;
                let row = i % N >= 2 && s.board[i - 1] == v && s.board[i - 2] == v;
                let col = i >= 2 * N && s.board[i - N] == v && s.board[i - 2 * N] == v;
                if !row && !col {
                    s.board[i] = v;
                    break;
                }
            }
        }
        if any(&mut s.board) {
            return;
        }
    }
}

fn key(s: &mut State, id: u8, kind: u8) {
    if id == 5 && kind == PRESS {
        s.held = !s.held;
        return;
    }
    let Some(d) = Dir::of_key(id) else { return };
    let (x, y) = ((s.at % N) as i16 + d.dx(), (s.at / N) as i16 + d.dy());
    if !(0..N as i16).contains(&x) || !(0..N as i16).contains(&y) {
        return;
    }
    let to = y as usize * N + x as usize;
    if s.held {
        s.board.swap(s.at, to);
        s.held = false;
        s.chain = 0;
        if alike(&s.board, &mut s.marks) > 0 {
            s.swaps -= 1;
            s.news = true;
            blink(s);
        } else {
            (s.phase, s.timer) = (Phase::Back(s.at, to), 2_500);
        }
        s.at = to;
    } else {
        s.at = to;
    }
}

fn blink(s: &mut State) {
    s.chain += 1;
    s.score += s.marks.iter().filter(|&&m| m).count() as u32 * 10 * s.chain;
    (s.phase, s.timer, s.news) = (Phase::Blink, 3_000, true);
}

fn go(s: &mut State) {
    match s.phase {
        Phase::Back(a, b) => {
            s.board.swap(a, b);
            s.at = a;
            s.phase = Phase::Wait;
        }
        Phase::Blink => {
            for i in 0..N * N {
                if s.marks[i] {
                    s.board[i] = 0;
                }
            }
            s.marks = [false; N * N];
            (s.phase, s.timer) = (Phase::Fall, 500);
        }
        Phase::Fall => {
            // Everything over a hole falls by one, and a new one comes at the top.
            let mut moved = false;
            for x in 0..N {
                let Some(hole) = (0..N).rev().find(|y| s.board[y * N + x] == 0) else { continue };
                for y in (1..=hole).rev() {
                    s.board[y * N + x] = s.board[(y - 1) * N + x];
                }
                s.board[x] = s.rng.below(6) as u8 + 1;
                moved = true;
            }
            if moved {
                s.timer = 500;
            } else if alike(&s.board, &mut s.marks) > 0 {
                blink(s);
            } else if s.swaps == 0 {
                s.best = s.best.max(s.score);
                (s.phase, s.full) = (Phase::Over, true);
            } else {
                if !any(&mut s.board) {
                    mix(s);
                }
                s.phase = Phase::Wait;
            }
        }
        _ => {}
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let full = core::mem::replace(&mut s.full, false);
    if full {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"GEMS", b"");
        s.seen = [0xFF; N * N];
        s.news = true;
        for (i, line) in [b"5 TAKE" as &[u8], b"ARROWS", b"2 4 6 8"].into_iter().enumerate() {
            text(api, 117, 92 + i as i16 * 12, line, p.dim, p.bg, F6);
        }
    }
    if core::mem::replace(&mut s.news, false) {
        for (y, name, v) in [(18, b"POINTS" as &[u8], s.score), (44, b"SWAPS", s.swaps), (70, b"BEST", s.best)] {
            (api.fill_rect)(117, y, 43, 21, p.bg);
            if name != b"BEST" || v > 0 {
                text(api, 117, y, name, p.dim, p.bg, F6);
                text(api, 117, y + 10, Num::new(api, v).as_bytes(), p.text, p.bg, F6);
            }
        }
    }
    let lit = s.timer / 750 % 2 == 0;
    for i in 0..N * N {
        let gone = s.phase == Phase::Blink && s.marks[i] && lit;
        let look = if gone { 0 } else { s.board[i] } | ((i == s.at) as u8) << 4 | ((i == s.at && s.held) as u8) << 5;
        if s.seen[i] == look {
            continue;
        }
        s.seen[i] = look;
        let (x, y) = ((i % N) as i16 * CELL, TOP + (i / N) as i16 * CELL);
        let bg = if (i % N + i / N) % 2 == 0 { p.card } else { p.bg };
        (api.fill_rect)(x, y, CELL as u16, CELL as u16, if look & 32 != 0 { p.line } else { bg });
        if look & 15 > 0 {
            let kind = (look & 15) as usize - 1;
            clip::sprite(api, TOP, x + 2, y + 2, &SHAPES[kind], COLORS[kind]);
        }
        if look & 16 != 0 {
            let size = CELL as u16;
            for (dx, dy, w, h) in [(0, 0, size, 1), (0, CELL - 1, size, 1), (0, 0, 1, size), (CELL - 1, 0, 1, size)] {
                (api.fill_rect)(x + dx, y + dy, w, h, p.accent);
            }
        }
    }
    if full {
        match s.phase {
            Phase::Ready => panel(api, &[(b"THREE ALIKE IN A ROW", p.text), (b"5 TAKES ONE, THEN AN", p.text), (b"ARROW SWAPS IT", p.text), (b"ANY KEY STARTS", p.dim)]),
            Phase::Over => {
                let line = Line::new().n(api, s.score).s(b" POINTS");
                panel(api, &[(line.as_bytes(), p.ok), (b"MENU AGAIN", p.dim)]);
            }
            _ => {}
        }
    }
}
