//! BATTLESHIP: find the radio's five ships before it finds yours. Both fleets are placed by
//! chance; * gives you another one before the first shot.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const N: usize = 10;
const CELL: i16 = 7;
const LEFT: [i16; 2] = [6, 84];
const TOP: i16 = 29;
/// Low bits: which ship, from 1. The high bit: shot at.
const SHOT: u8 = 0x80;
static SHIPS: [u8; 5] = [5, 4, 3, 3, 2];
static NAMES: [&[u8]; 5] = [b"CARRIER", b"BATTLESHIP", b"CRUISER", b"SUBMARINE", b"PATROL BOAT"];
/// The radio thinks for this long.
const THINK: u32 = 7_000;

type Sea = [u8; N * N];

#[derive(Clone, Copy, PartialEq)]
enum Last {
    None,
    Miss,
    Hit,
    Sunk(u8),
}

struct State {
    /// The radio's sea, then yours.
    seas: [Sea; 2],
    at: usize,
    last: [Last; 2],
    /// The radio's last shot, and how long until its next one, or 0 if it's your turn.
    shot: usize,
    wait: u32,
    /// 1 when you've won, 2 for the radio.
    won: u8,
    rng: Rng,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State {
    seas: [[0; N * N]; 2], at: 0, last: [Last::None; 2], shot: 0, wait: 0, won: 0, rng: Rng::new(), full: true, dirty: true,
};

/// Puts the five ships somewhere, not on each other.
pub fn place(rng: &mut Rng, sea: &mut Sea) {
    *sea = [0; N * N];
    for (i, &len) in SHIPS.iter().enumerate() {
        loop {
            let across = rng.below(2) == 0;
            let (a, b) = (rng.below(N as u32) as usize, rng.below(N as u32 + 1 - len as u32) as usize);
            let (first, step) = if across { (a * N + b, 1) } else { (b * N + a, N) };
            if (0..len as usize).all(|k| sea[first + k * step] == 0) {
                for k in 0..len as usize {
                    sea[first + k * step] = i as u8 + 1;
                }
                break;
            }
        }
    }
}

fn afloat(sea: &Sea, ship: u8) -> bool {
    sea.contains(&ship)
}

fn fire(sea: &mut Sea, at: usize) -> Last {
    let ship = sea[at];
    sea[at] |= SHOT;
    match ship {
        0 => Last::Miss,
        n if afloat(sea, n) => Last::Hit,
        n => Last::Sunk(n),
    }
}

/// The next cell that way, if there is one: up, down, left, right.
fn beside(at: usize, way: usize) -> Option<usize> {
    match way {
        0 => at.checked_sub(N),
        1 => (at + N < N * N).then_some(at + N),
        2 => (at % N > 0).then(|| at - 1),
        _ => (at % N < N - 1).then_some(at + 1),
    }
}

/// Where the radio shoots. It only knows what a player would: which shots hit, and which
/// ships are sunk.
pub fn choose(rng: &mut Rng, sea: &Sea) -> usize {
    let wounded = |c: usize| sea[c] > SHOT && afloat(sea, sea[c] & !SHOT);
    let (mut best, mut most) = (0, 0);
    for at in (0..N * N).filter(|&c| sea[c] & SHOT == 0) {
        // A checkerboard finds every ship, so those cells come first.
        let mut value = 1 + rng.below(6) + if (at / N + at % N) % 2 == 0 { 8 } else { 0 };
        for way in 0..4 {
            if let Some(next) = beside(at, way).filter(|&c| wounded(c)) {
                value += 50;
                // Two in a line: go on that way.
                if beside(next, way).map_or(false, wounded) {
                    value += 100;
                }
            }
        }
        if value > most {
            (best, most) = (at, value);
        }
    }
    best
}

/// For the tests.
#[allow(dead_code)]
pub fn now() -> (&'static [Sea; 2], usize, u8) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    (&s.seas, s.at, s.won)
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            fresh(api, s);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS | REPEAT } if s.won == 0 => {
            if let Some(d) = Dir::of_key(id) {
                let x = (s.at % N) as i16 + d.dx() + N as i16;
                let y = (s.at / N) as i16 + d.dy() + N as i16;
                s.at = y as usize % N * N + x as usize % N;
                s.dirty = true;
            } else if matches!(id, 5 | KEY_MENU) && s.wait == 0 && s.seas[0][s.at] & SHOT == 0 {
                s.last[0] = fire(&mut s.seas[0], s.at);
                s.dirty = true;
                if (1..=5).any(|n| afloat(&s.seas[0], n)) { s.wait = THINK } else { s.won = 1 }
            } else if id == KEY_STAR && s.last[0] == Last::None {
                place(&mut s.rng, &mut s.seas[1]);
                s.dirty = true;
            }
        }
        AppEvent::Key { id: KEY_MENU, kind: PRESS } => fresh(api, s),
        AppEvent::Tick { dt_100us } if s.wait > 0 => {
            s.wait = s.wait.saturating_sub(dt_100us);
            if s.wait == 0 {
                s.shot = choose(&mut s.rng, &s.seas[1]);
                s.last[1] = fire(&mut s.seas[1], s.shot);
                if !(1..=5).any(|n| afloat(&s.seas[1], n)) {
                    s.won = 2;
                }
                s.dirty = true;
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn fresh(api: &Api, s: &mut State) {
    s.rng.seed(api);
    for sea in &mut s.seas {
        place(&mut s.rng, sea);
    }
    (s.at, s.last, s.wait, s.won, s.full) = (44, [Last::None; 2], 0, 0, true);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"BATTLESHIP", b"");
        text(api, LEFT[0], 18, b"THE RADIO'S", p.dim, p.bg, F6);
        text(api, LEFT[1], 18, b"YOURS", p.dim, p.bg, F6);
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    for (i, sea) in s.seas.iter().enumerate() {
        for (at, &c) in sea.iter().enumerate() {
            let (x, y) = (LEFT[i] + (at % N) as i16 * CELL, TOP + (at / N) as i16 * CELL);
            let ship = c & !SHOT;
            // Yours are shown, and the radio's once it's over.
            let seen = i == 1 || s.won != 0;
            let color = match (c & SHOT != 0, ship) {
                (true, 0) => p.card,
                (true, n) if !afloat(sea, n) => p.alert,
                (true, _) => p.warn,
                (false, 1..) if seen => p.dim,
                _ => p.card_hi,
            };
            (api.fill_rect)(x, y, CELL as u16 - 1, CELL as u16 - 1, color);
            if c == SHOT {
                (api.fill_rect)(x + 2, y + 2, 2, 2, p.text);
            }
            let ring = if i == 0 { s.won == 0 && at == s.at } else { s.last[1] != Last::None && at == s.shot };
            // The lines around it, in the gaps between the cells.
            if ring || i == 0 || s.last[1] != Last::None {
                let color = if ring { if i == 0 { p.accent } else { p.text } } else { continue };
                for (dx, dy, w, h) in [(0, 0, 6, 1), (0, 5, 6, 1), (0, 0, 1, 6), (5, 0, 1, 6)] {
                    (api.fill_rect)(x + dx, y + dy, w, h, color);
                }
            }
        }
    }
    (api.fill_rect)(0, 102, W as u16, 26, p.bg);
    if s.won != 0 {
        let (line, color): (&[u8], u16) = if s.won == 1 { (b"YOU SANK THEM ALL", p.ok) } else { (b"YOUR FLEET IS GONE", p.warn) };
        text(api, 6, 103, line, color, p.bg, F6);
        text(api, 6, 115, b"MENU AGAIN", p.dim, p.bg, F6);
        return;
    }
    if s.last[0] == Last::None {
        text(api, 6, 103, b"2 4 6 8 MOVE  5 FIRE", p.dim, p.bg, F6);
        text(api, 6, 115, b"* PLACES YOURS ANEW", p.dim, p.bg, F6);
        return;
    }
    for (i, who) in [b"YOU: " as &[u8], b"RADIO: "].into_iter().enumerate() {
        let (what, color): (&[u8], u16) = match s.last[i] {
            Last::None => continue,
            Last::Miss => (b"MISSED", p.dim),
            Last::Hit => (b"HIT", p.warn),
            Last::Sunk(n) => (NAMES[n as usize - 1], p.alert),
        };
        let y = 103 + i as i16 * 12;
        let mut x = text(api, 6, y, who, p.text, p.bg, F6);
        if let Last::Sunk(_) = s.last[i] {
            x = text(api, x, y, b"SANK ", color, p.bg, F6);
        }
        text(api, x, y, what, color, p.bg, F6);
    }
}
