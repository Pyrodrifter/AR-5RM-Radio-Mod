//! FIFTEEN: slide the numbers into order. The keys move the number into the gap.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const N: usize = 16;
const CELL: i16 = 27;
const LEFT: i16 = 6;
const TOP: i16 = 17;

struct State {
    /// 0 is the gap.
    cells: [u8; N],
    moves: u32,
    best: u32,
    time: u32,
    done: bool,
    rng: Rng,
    full: bool,
    dirty: bool,
}

static mut STATE: State =
    State { cells: [0; N], moves: 0, best: 0, time: 0, done: false, rng: Rng::new(), full: true, dirty: true };

fn right(cells: &[u8; N]) -> bool {
    cells.iter().enumerate().all(|(i, &c)| c as usize == (i + 1) % N)
}

/// Moves the number that can go that way, if there is one.
pub fn slide(cells: &mut [u8; N], d: Dir) -> bool {
    let gap = cells.iter().position(|&c| c == 0).unwrap_or(0) as i16;
    // It comes from the other side of the gap.
    let (x, y) = (gap % 4 - d.dx(), gap / 4 - d.dy());
    if !(0..4).contains(&x) || !(0..4).contains(&y) {
        return false;
    }
    cells.swap(gap as usize, (y * 4 + x) as usize);
    true
}

/// For the tests.
#[allow(dead_code)]
pub fn cells() -> &'static mut [u8; N] {
    unsafe { &mut *core::ptr::addr_of_mut!(STATE.cells) }
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            s.best = 0;
            fresh(api, s);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: KEY_MENU, kind: SINGLE } => fresh(api, s),
        AppEvent::Key { id, kind: PRESS | REPEAT } if !s.done => {
            if Dir::of_key(id).map_or(false, |d| slide(&mut s.cells, d)) {
                s.moves += 1;
                s.dirty = true;
                if right(&s.cells) {
                    s.done = true;
                    s.best = if s.best == 0 { s.moves } else { s.best.min(s.moves) };
                }
            }
        }
        AppEvent::Tick { dt_100us } if !s.done && s.moves > 0 => {
            let was = s.time / 10_000;
            s.time += dt_100us;
            s.dirty |= s.time / 10_000 != was;
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn fresh(api: &Api, s: &mut State) {
    s.rng.seed(api);
    for i in 0..N {
        s.cells[i] = ((i + 1) % N) as u8;
    }
    // Mixed with real moves, so it can always be solved.
    while right(&s.cells) {
        for _ in 0..400 {
            slide(&mut s.cells, [Dir::Up, Dir::Down, Dir::Left, Dir::Right][s.rng.below(4) as usize]);
        }
    }
    (s.moves, s.time, s.done, s.full) = (0, 0, false, true);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"FIFTEEN", b"");
        text(api, 121, 104, b"MENU", p.dim, p.bg, F6);
        text(api, 121, 115, b"NEW", p.dim, p.bg, F6);
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    for (i, &c) in s.cells.iter().enumerate() {
        let (x, y) = (LEFT + i as i16 % 4 * CELL, TOP + i as i16 / 4 * CELL);
        let size = CELL as u16 - 2;
        if c == 0 {
            (api.fill_rect)(x, y, size, size, p.bg);
            continue;
        }
        // In its place already?
        let home = c as usize == i + 1;
        (api.fill_rect)(x, y, size, size, if home { p.card_hi } else { p.card });
        (api.fill_rect)(x, y + size as i16 - 2, size, 2, if home { p.accent } else { p.line });
        text_center(api, x + 13, y + 3, Num::new(api, c as u32).as_bytes(), p.text, if home { p.card_hi } else { p.card }, F9);
    }
    for (y, label, v) in [(18, b"MOVES" as &[u8], s.moves), (46, b"TIME", s.time / 10_000), (74, b"BEST", s.best)] {
        (api.fill_rect)(121, y, 38, 24, p.bg);
        if label != b"BEST" || v > 0 {
            text(api, 121, y, label, p.dim, p.bg, F6);
            text(api, 121, y + 11, Num::new(api, v.min(99_999)).as_bytes(), p.text, p.bg, F6);
        }
    }
    if s.done {
        let line = Line::new().s(b"DONE IN ").n(api, s.moves).s(b" MOVES");
        panel(api, &[(line.as_bytes(), p.ok), (b"MENU AGAIN", p.dim)]);
    }
}
