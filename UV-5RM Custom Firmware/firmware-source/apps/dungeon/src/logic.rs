//! DUNGEON: a maze from the inside, in 3D. Find the green door. * shows the map of where
//! you've been.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const N: usize = 17;
const STEP: u32 = 300;
/// Places are in 256ths of a cell, and a full turn is 256 too.
const ONE: i32 = 256;
const TOP: i16 = 14;
const TALL: i32 = H as i32 - TOP as i32;
/// The picture is drawn in strips this wide.
const STRIP: i16 = 4;
const STRIPS: i32 = (W / STRIP) as i32;
const FLOOR: u8 = 0;
const WALL: u8 = 1;
pub const DOOR: u8 = 2;
const SEEN: u8 = 4;

/// A quarter turn, times 256.
static SIN: [u16; 65] = [
    0, 6, 13, 19, 25, 31, 38, 44, 50, 56, 62, 68, 74, 80, 86, 92,
    98, 104, 109, 115, 121, 126, 132, 137, 142, 147, 152, 157, 162, 167, 172, 177,
    181, 185, 190, 194, 198, 202, 206, 209, 213, 216, 220, 223, 226, 229, 231, 234,
    237, 239, 241, 243, 245, 247, 248, 250, 251, 252, 253, 254, 255, 255, 256, 256,
    256,
];

fn sin(a: u8) -> i32 {
    let i = (a & 127) as usize;
    let v = SIN[if i <= 64 { i } else { 128 - i }] as i32;
    if a < 128 { v } else { -v }
}

fn way(a: u8) -> (i32, i32) {
    (sin(a.wrapping_add(64)), sin(a))
}

pub type Map = [u8; N * N];

/// Digs a maze into solid rock, two cells at a time, then opens a few walls more so there's
/// more than one way round. The door is in the far corner.
pub fn dig(rng: &mut Rng, map: &mut Map) {
    map.fill(WALL);
    let mut path = [0u8; 64];
    let mut n = 1;
    let mut at = N + 1;
    // Cells are kept by their number in the 8 by 8 maze.
    let small = |at: usize| ((at / N / 2) * 8 + at % N / 2) as u8;
    let big = |c: u8| (c as usize / 8 * 2 + 1) * N + c as usize % 8 * 2 + 1;
    path[0] = small(at);
    map[at] = FLOOR;
    loop {
        let (first, step) = (rng.below(4), if rng.below(2) == 0 { 1 } else { 3 });
        let next = (0..4).find_map(|k| {
            let (dx, dy) = [(1, 0), (0, 1), (-1, 0), (0, -1)][((first + k * step) % 4) as usize];
            let (x, y) = ((at % N) as i32 + dx * 2, (at / N) as i32 + dy * 2);
            let inside = (1..N as i32 - 1).contains(&x) && (1..N as i32 - 1).contains(&y);
            let to = (y * N as i32 + x) as usize;
            (inside && map[to] == WALL).then(|| (to, (to as i32 - dy * N as i32 - dx) as usize))
        });
        if let Some((to, between)) = next {
            map[between] = FLOOR;
            map[to] = FLOOR;
            at = to;
            path[n] = small(at);
            n += 1;
        } else if n > 1 {
            n -= 1;
            at = big(path[n - 1]);
        } else {
            break;
        }
    }
    for _ in 0..10 {
        let (x, y) = (1 + rng.below(N as u32 - 2) as usize, 1 + rng.below(N as u32 - 2) as usize);
        // Only between two cells, never a corner.
        if x % 2 != y % 2 {
            map[y * N + x] = FLOOR;
        }
    }
    map[(N - 2) * N + N - 2] = DOOR;
}

struct State {
    map: Map,
    x: i32,
    y: i32,
    angle: u8,
    level: u32,
    time: u32,
    clock: u32,
    held: Held,
    chart: bool,
    done: bool,
    /// What to do, until the first key.
    help: bool,
    rng: Rng,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State {
    map: [0; N * N], x: 0, y: 0, angle: 0, level: 0, time: 0, clock: 0, held: Held::new(), chart: false, done: false, help: false,
    rng: Rng::new(), full: true, dirty: true,
};

/// For the tests: the map, where you are, which way you look, and if you've found the door.
#[allow(dead_code)]
pub fn now() -> (&'static Map, (i32, i32), u8, bool) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    (&s.map, (s.x, s.y), s.angle, s.done)
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            s.level = 0;
            next(api, s);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: KEY_MENU, kind: PRESS } if s.done => next(api, s),
        AppEvent::Key { id: KEY_STAR, kind: PRESS } if !s.done => {
            (s.chart, s.help) = (!s.chart, false);
            s.full = true;
        }
        AppEvent::Key { id, kind } => {
            s.held.update(id, kind);
            s.dirty |= core::mem::replace(&mut s.help, false);
        }
        AppEvent::Tick { dt_100us } if !s.done => {
            s.clock += dt_100us;
            s.time = (s.time + dt_100us).min(STEP * 3);
            while s.time >= STEP && !s.done {
                s.time -= STEP;
                step(s);
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn next(api: &Api, s: &mut State) {
    s.level += 1;
    s.rng.seed(api);
    dig(&mut s.rng, &mut s.map);
    (s.x, s.y) = (ONE + ONE / 2, ONE + ONE / 2);
    // Looks down the open way.
    s.angle = if s.map[N + 2] == FLOOR { 0 } else { 64 };
    (s.clock, s.time, s.chart, s.done, s.full) = (0, 0, false, false, true);
    s.map[N + 1] |= SEEN;
    s.help = s.level == 1;
    s.held.clear();
}

fn cell(s: &State, x: i32, y: i32) -> u8 {
    s.map[(y / ONE) as usize * N + (x / ONE) as usize] & 3
}

fn step(s: &mut State) {
    let (left, right) = (s.held.has(4), s.held.has(6));
    let (on, back) = (s.held.has(2) || s.held.has(KEY_UP), s.held.has(8) || s.held.has(KEY_DOWN));
    if left != right {
        s.angle = s.angle.wrapping_add(if left { 252 } else { 4 });
        s.dirty = true;
    }
    if on != back {
        let d = way(s.angle);
        let by = if on { 24 } else { -16 };
        let (dx, dy) = (d.0 * by / ONE, d.1 * by / ONE);
        // Kept a little off the walls, and it slides along them.
        let room = |v: i32| v.signum() * 50;
        if cell(s, s.x + dx + room(dx), s.y) != WALL {
            s.x += dx;
        }
        if cell(s, s.x, s.y + dy + room(dy)) != WALL {
            s.y += dy;
        }
        s.map[(s.y / ONE) as usize * N + (s.x / ONE) as usize] |= SEEN;
        s.done = cell(s, s.x + dx + room(dx), s.y) == DOOR || cell(s, s.x, s.y + dy + room(dy)) == DOOR;
        s.dirty = true;
        if s.done {
            s.held.clear();
        }
    }
}

/// How far it is to the wall in front of a strip, straight ahead, what it is, and if it's a
/// side that faces up or down.
fn look(s: &State, strip: i32) -> (i32, u8, bool) {
    let d = way(s.angle);
    // From -170 to 170: about 67 degrees across.
    let side = (strip * 2 + 1 - STRIPS) * 170 / STRIPS;
    let (rx, ry) = (d.0 - d.1 * side / ONE, d.1 + d.0 * side / ONE);
    let far = |r: i32| if r == 0 { 1 << 20 } else { ONE * ONE / r.abs() };
    let (gx, gy) = (far(rx), far(ry));
    let (mut cx, mut cy) = (s.x / ONE, s.y / ONE);
    let part = |v: i32, r: i32| if r < 0 { v % ONE } else { ONE - v % ONE };
    let (mut nx, mut ny) = (part(s.x, rx) * gx / ONE, part(s.y, ry) * gy / ONE);
    loop {
        let flat = ny < nx;
        let dist = if flat { ny } else { nx };
        if flat {
            cy += ry.signum();
            ny += gy;
        } else {
            cx += rx.signum();
            nx += gx;
        }
        let what = s.map[cy as usize * N + cx as usize] & 3;
        if what != FLOOR {
            return (dist.max(24), what, flat);
        }
    }
}

/// Darker, in 32nds.
fn shade(c: u16, by: u32) -> u16 {
    let c = c as u32;
    let part = |shift: u32, mask: u32| ((c >> shift & mask) * by / 32) << shift;
    (part(11, 31) | part(5, 63) | part(0, 31)) as u16
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"DUNGEON", Line::new().s(b"LEVEL ").n(api, s.level).as_bytes());
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    if s.chart {
        return chart(api, s);
    }
    for i in 0..STRIPS {
        let (dist, what, flat) = look(s, i);
        let h = (TALL * ONE * 7 / 8 / dist).min(TALL) as i16 & !1;
        let x = i as i16 * STRIP;
        let top = TOP + (TALL as i16 - h) / 2;
        let bright = (32 * 300 / (dist as u32 + 200)).clamp(5, 32) * if flat { 3 } else { 4 } / 4;
        let color = shade(if what == DOOR { p.ok } else { p.accent }, bright);
        (api.fill_rect)(x, TOP, STRIP as u16, (top - TOP) as u16, p.bg);
        (api.fill_rect)(x, top, STRIP as u16, h as u16, color);
        (api.fill_rect)(x, top + h, STRIP as u16, (H - top - h) as u16, p.card);
    }
    if s.done {
        let line = Line::new().s(b"OUT IN ").n(api, s.clock / 10_000).s(b" SECONDS");
        panel(api, &[(line.as_bytes(), p.ok), (b"MENU NEXT LEVEL", p.dim)]);
    } else if s.help {
        panel(api, &[(b"FIND THE GREEN DOOR", p.text), (b"2 AND 8 WALK", p.dim), (b"4 AND 6 TURN", p.dim), (b"* THE MAP", p.dim)]);
    }
}

fn chart(api: &Api, s: &State) {
    let p = pal();
    let size = 6;
    let (left, top) = ((W - N as i16 * size) / 2, TOP + 6);
    for y in 0..N {
        for x in 0..N {
            // Walls show up next to a cell you've been in.
            let mut near = false;
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (2, 1), (1, 2), (0, 2), (2, 0), (2, 2), (1, 1)] {
                let (a, b) = (x + dx, y + dy);
                near |= (1..=N).contains(&a) && (1..=N).contains(&b) && s.map[(b - 1) * N + a - 1] & SEEN != 0;
            }
            let c = s.map[y * N + x];
            let color = match c & 3 {
                _ if !near => p.bg,
                WALL => p.card_hi,
                DOOR => p.ok,
                _ if c & SEEN != 0 => p.line,
                _ => p.bg,
            };
            (api.fill_rect)(left + x as i16 * size, top + y as i16 * size, size as u16, size as u16, color);
        }
    }
    let at = |v: i32| (v * size as i32 / ONE) as i16;
    let (x, y) = (left + at(s.x), top + at(s.y));
    let d = way(s.angle);
    (api.fill_rect)(x - 1, y - 1, 3, 3, p.accent);
    (api.draw_line)(x, y, x + (d.0 * 6 / ONE) as i16, y + (d.1 * 6 / ONE) as i16, p.accent);
}
