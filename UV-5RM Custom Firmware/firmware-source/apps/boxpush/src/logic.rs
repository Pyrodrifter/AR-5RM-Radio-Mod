//! BOX PUSH: get every box onto a mark. Boxes can be pushed, one at a time, never pulled.
//! The levels are in `levels.txt`, easiest first, and each one can be solved.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

static LEVELS: &[u8] = include_bytes!("levels.txt");
const COLS: usize = 10;
const ROWS: usize = 8;
const CELL: i16 = 13;
const TOP: i16 = 15;
const WALL: u8 = 1;
const MARK: u8 = 2;
const BOX: u8 = 4;
/// Moves that can be taken back.
const BACK: usize = 128;

pub type Room = [u8; COLS * ROWS];

/// The room and where you start.
pub fn level(n: usize) -> Option<(Room, usize)> {
    let mut room = [0; COLS * ROWS];
    let (mut at, mut row, mut now, mut any) = (0, 0, 0, false);
    for line in LEVELS.split(|&c| c == b'\n') {
        if line.is_empty() {
            (row, now) = (0, now + 1);
            continue;
        }
        if now == n && row < ROWS {
            any = true;
            for (x, &c) in line.iter().enumerate().take(COLS) {
                let i = row * COLS + x;
                room[i] = match c {
                    b'#' => WALL,
                    b'.' => MARK,
                    b'$' => BOX,
                    b'*' => MARK | BOX,
                    b'+' => MARK,
                    _ => 0,
                };
                if matches!(c, b'@' | b'+') {
                    at = i;
                }
            }
        }
        row += 1;
    }
    any.then_some((room, at))
}

pub fn solved(room: &Room) -> bool {
    room.iter().all(|c| c & (MARK | BOX) != BOX)
}

struct State {
    room: Room,
    at: usize,
    level: usize,
    moves: u32,
    /// Each move: which way, and if it pushed a box.
    back: [u8; BACK],
    done: bool,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State {
    room: [0; COLS * ROWS], at: 0, level: 0, moves: 0, back: [0; BACK], done: false, full: true, dirty: true,
};

/// For the tests.
#[allow(dead_code)]
pub fn now() -> (&'static Room, usize, usize) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    (&s.room, s.at, s.level)
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.level = 0;
            load(s);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: kind @ (PRESS | REPEAT) } => {
            if s.done {
                if id == KEY_MENU || id == 5 {
                    s.level += 1;
                    load(s);
                }
            } else if let Some(d) = Dir::of_key(id) {
                walk(s, d);
            } else if kind == PRESS {
                match id {
                    KEY_STAR => undo(s),
                    0 => load(s),
                    KEY_POUND => {
                        s.level += 1;
                        load(s);
                    }
                    _ => {}
                }
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn load(s: &mut State) {
    let next = level(s.level).or_else(|| {
        s.level = 0;
        level(0)
    });
    if let Some((room, at)) = next {
        (s.room, s.at) = (room, at);
    }
    (s.moves, s.done, s.full) = (0, false, true);
}

fn step(d: Dir) -> isize {
    d.dy() as isize * COLS as isize + d.dx() as isize
}

/// Every room has walls all around, so a step never leaves it.
fn walk(s: &mut State, d: Dir) {
    let to = (s.at as isize + step(d)) as usize;
    if s.room[to] & WALL != 0 {
        return;
    }
    let push = s.room[to] & BOX != 0;
    if push {
        let next = (to as isize + step(d)) as usize;
        if s.room[next] & (WALL | BOX) != 0 {
            return;
        }
        s.room[to] &= !BOX;
        s.room[next] |= BOX;
    }
    s.back[s.moves as usize % BACK] = d as u8 | (push as u8) << 2 | 8;
    s.at = to;
    s.moves += 1;
    s.dirty = true;
    s.done = push && solved(&s.room);
}

fn undo(s: &mut State) {
    if s.moves == 0 {
        return;
    }
    let was = core::mem::replace(&mut s.back[(s.moves as usize - 1) % BACK], 0);
    if was == 0 {
        return;
    }
    let by = step([Dir::Up, Dir::Down, Dir::Left, Dir::Right][(was & 3) as usize]);
    if was & 4 != 0 {
        s.room[(s.at as isize + by) as usize] &= !BOX;
        s.room[s.at] |= BOX;
    }
    s.at = (s.at as isize - by) as usize;
    s.moves -= 1;
    s.dirty = true;
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"BOX PUSH", Line::new().s(b"LEVEL ").n(api, s.level as u32 + 1).as_bytes());
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    for (i, &c) in s.room.iter().enumerate() {
        let (x, y) = ((i % COLS) as i16 * CELL + 1, TOP + (i / COLS) as i16 * CELL);
        let size = CELL as u16;
        if c & WALL != 0 {
            (api.fill_rect)(x, y, size, size, p.card_hi);
            (api.fill_rect)(x, y + CELL - 1, size, 1, p.bg);
            continue;
        }
        (api.fill_rect)(x, y, size, size, p.bg);
        if c & BOX != 0 {
            let color = if c & MARK != 0 { p.ok } else { p.accent };
            (api.fill_rect)(x + 1, y + 1, size - 2, size - 2, color);
            (api.fill_rect)(x + 3, y + 3, size - 6, size - 6, p.bg);
            (api.fill_rect)(x + 4, y + 4, size - 8, size - 8, color);
        } else if c & MARK != 0 {
            (api.fill_rect)(x + 5, y + 5, 4, 4, p.warn);
        }
        if i == s.at {
            // You: a head and a body.
            (api.fill_rect)(x + 5, y + 1, 4, 4, p.text);
            (api.fill_rect)(x + 3, y + 6, 8, 3, p.text);
            (api.fill_rect)(x + 5, y + 9, 4, 1, p.text);
            (api.fill_rect)(x + 4, y + 10, 2, 3, p.text);
            (api.fill_rect)(x + 8, y + 10, 2, 3, p.text);
        }
    }
    // The strip to the right of the room.
    (api.fill_rect)(133, 18, 26, 10, p.bg);
    text(api, 134, 18, Num::new(api, s.moves.min(9999)).as_bytes(), p.text, p.bg, F6);
    for (i, line) in [b"*BACK", b"0NEW ", b"#SKIP"].iter().enumerate() {
        let y = 40 + i as i16 * 14;
        text(api, 132, y, &line[..1], p.accent, p.bg, F5);
        text(api, 139, y, &line[1..], p.dim, p.bg, F5);
    }
    if s.done {
        let line = Line::new().s(b"DONE IN ").n(api, s.moves).s(b" MOVES");
        panel(api, &[(line.as_bytes(), p.ok), (b"MENU NEXT LEVEL", p.dim)]);
    }
}
