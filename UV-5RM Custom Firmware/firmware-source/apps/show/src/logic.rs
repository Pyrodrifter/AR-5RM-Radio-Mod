//! SHOW: things to look at. It keeps the backlight on.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const N: usize = 5;
static NAMES: [&[u8]; N] = [b"1 STARS", b"2 RAIN", b"3 BOUNCE", b"4 PLASMA", b"5 FIREWORKS"];
/// Between pictures.
static PACE: [u32; N] = [400, 700, 300, 1_000, 400];
/// How long the name shows.
const NAMED: u32 = 20_000;
const DOTS: usize = 40;
/// A quarter of a circle in 8 steps.
static SINE: [i8; 9] = [0, 12, 24, 35, 45, 53, 59, 62, 64];
static COLORS: [u16; 6] = [0xF9A6, 0xFEA0, 0x3F0A, 0x3D9F, 0xF81F, 0xFFFF];
const BOX_W: i16 = 60;
const BOX_H: i16 = 26;

/// Place and speed in 16ths of a pixel; for a star, `life` is how far away it is.
#[derive(Clone, Copy)]
struct Dot {
    x: i16,
    y: i16,
    vx: i16,
    vy: i16,
    life: i16,
    /// Where it was drawn; -1 is nowhere.
    was: (i16, i16),
}

const NO_DOT: Dot = Dot { x: 0, y: 0, vx: 0, vy: 0, life: 0, was: (-1, 0) };

struct State {
    which: usize,
    dots: [Dot; DOTS],
    time: u32,
    since: u32,
    count: u32,
    color: u16,
    named: bool,
    full: bool,
    dirty: bool,
    rng: Rng,
}

static mut STATE: State = State {
    which: 0,
    dots: [NO_DOT; DOTS],
    time: 0,
    since: 0,
    count: 0,
    color: 0,
    named: true,
    full: true,
    dirty: true,
    rng: Rng::new(),
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            (api.set_backlight_hold)(true);
            s.rng.seed(api);
            choose(s, 0);
        }
        AppEvent::Leave => (api.set_backlight_hold)(false),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS } => match id {
            KEY_UP => choose(s, (s.which + N - 1) % N),
            KEY_DOWN | KEY_MENU => choose(s, (s.which + 1) % N),
            1..=5 => choose(s, id as usize - 1),
            _ => {}
        },
        AppEvent::Tick { dt_100us } => {
            s.time += dt_100us;
            s.since = s.since.saturating_add(dt_100us);
            if s.time >= PACE[s.which] {
                s.time = 0;
                s.dirty = true;
            }
        }
        AppEvent::Draw => {
            if core::mem::replace(&mut s.full, false) {
                (api.fill_rect)(0, 0, W as u16, H as u16, 0);
            }
            if core::mem::replace(&mut s.dirty, false) {
                s.count = s.count.wrapping_add(1);
                match s.which {
                    0 => stars(api, s),
                    1 => rain(api, s),
                    2 => bounce(api, s),
                    3 => plasma(api, s),
                    _ => fireworks(api, s),
                }
                let named = s.since < NAMED;
                if named {
                    text(api, 4, H - 12, NAMES[s.which], 0xC618, 0, F6);
                } else if s.named {
                    (api.fill_rect)(4, H - 12, 66, 10, 0);
                }
                s.named = named;
            }
        }
        _ => {}
    }
    AppResult::Continue
}

fn choose(s: &mut State, which: usize) {
    s.which = which;
    s.dots = [NO_DOT; DOTS];
    (s.time, s.since, s.count, s.named, s.full, s.dirty) = (0, 0, 0, true, true, true);
}

/// Moves a dot's picture, if it's still on the screen. False if it isn't.
fn dot(api: &Api, d: &mut Dot, x: i16, y: i16, size: i16, color: u16) -> bool {
    if d.was.0 >= 0 {
        (api.fill_rect)(d.was.0, d.was.1, 3, 3, 0);
        d.was.0 = -1;
    }
    let on = (0..W - 3).contains(&x) && (0..H - 3).contains(&y);
    if on {
        (api.fill_rect)(x, y, size as u16, size as u16, color);
        d.was = (x, y);
    }
    on
}

fn stars(api: &Api, s: &mut State) {
    for d in &mut s.dots {
        if d.life <= 0 {
            d.x = s.rng.below(2000) as i16 - 1000;
            d.y = s.rng.below(1600) as i16 - 800;
            d.life = 40 + s.rng.below(60) as i16;
        }
        d.life -= 1;
        let far = d.life.max(1);
        // Nearer is brighter and bigger.
        let gray = (31 - (far as u16).min(100) * 25 / 100) & 31;
        let size = if far < 25 { 3 } else if far < 55 { 2 } else { 1 };
        let (x, y) = (W / 2 + (d.x as i32 * 4 / far as i32) as i16, H / 2 + (d.y as i32 * 4 / far as i32) as i16);
        if !dot(api, d, x, y, size, gray << 11 | gray << 6 | gray) {
            d.life = 0;
        }
    }
}

/// Columns of letters. In a dot, x is the column's row and y how long it is.
fn rain(api: &Api, s: &mut State) {
    const ACROSS: usize = 26;
    for i in 0..ACROSS {
        let left = 2 + i as i16 * 6;
        let mut letter = |row: i16, color: u16| {
            if (0..12).contains(&row) {
                let c = 33 + s.rng.below(58) as u8;
                text(api, left, 4 + row * 10, &[c], color, 0, F6);
            }
        };
        let d = &mut s.dots[i];
        if d.y > 0 {
            letter(d.x - 1, 0x0580);
            letter(d.x - 4, 0x02C0);
            letter(d.x, 0xBFF7);
            let last = d.x - d.y;
            if (0..12).contains(&last) {
                (api.fill_rect)(left, 4 + last * 10, 6, 10, 0);
            }
            d.x += 1;
            if last >= 12 {
                d.y = 0;
            }
        } else if s.rng.below(12) == 0 {
            (d.x, d.y) = (0, 5 + s.rng.below(7) as i16);
        }
    }
}

fn bounce(api: &Api, s: &mut State) {
    let d = &mut s.dots[0];
    if d.vx == 0 {
        *d = Dot { x: s.rng.below(90) as i16, y: s.rng.below(90) as i16, vx: 1, vy: 1, life: 0, was: (-1, 0) };
        s.color = COLORS[0];
    }
    let (x, y) = (d.x, d.y);
    d.x += d.vx;
    d.y += d.vy;
    let mut hit = false;
    if d.x <= 0 || d.x >= W - BOX_W {
        d.vx = if d.x <= 0 { 1 } else { -1 };
        hit = true;
    }
    if d.y <= 0 || d.y >= H - BOX_H {
        d.vy = if d.y <= 0 { 1 } else { -1 };
        hit = true;
    }
    if hit || s.count == 1 {
        d.life = (d.life + 1) % COLORS.len() as i16;
        s.color = COLORS[d.life as usize];
    }
    let (nx, ny, color, all) = (d.x, d.y, s.color, hit || s.count % 64 == 1);
    // Only the edges it leaves and enters, so it doesn't flicker.
    (api.fill_rect)(if nx > x { x } else { x + BOX_W - 1 }, y, 1, BOX_H as u16, 0);
    (api.fill_rect)(x, if ny > y { y } else { y + BOX_H - 1 }, BOX_W as u16, 1, 0);
    if all {
        (api.fill_rect)(nx, ny, BOX_W as u16, BOX_H as u16, color);
    } else {
        for (dy, h) in [(0, 5), (21, 5)] {
            (api.fill_rect)(nx, ny + dy, BOX_W as u16, h, color);
        }
        for (dx, w) in [(0, 4), (57, 3)] {
            (api.fill_rect)(nx + dx, ny, w, BOX_H as u16, color);
        }
    }
    text(api, nx + 3, ny + 4, b"AR-5RM", 0, color, F9);
}

fn sine(a: i32) -> i32 {
    let a = a & 31;
    let up = |a: i32| SINE[if a <= 8 { a } else { 16 - a } as usize] as i32;
    if a < 16 { up(a) } else { -up(a - 16) }
}

fn plasma(api: &Api, s: &mut State) {
    const CELL: i16 = 8;
    let t = s.count as i32;
    for y in 0..(H / CELL) as i32 {
        for x in 0..(W / CELL) as i32 {
            let v = sine(x * 2 + t) + sine(y * 3 - t) + sine(x + y + t / 2) + sine(x - y * 2 + t / 3);
            // -256..=256 to a color: red, green and blue a third apart.
            let a = v / 8;
            let (r, g, b) = (sine(a) + 64, sine(a + 11) + 64, sine(a + 21) + 64);
            let color = (r * 31 / 128) << 11 | (g * 63 / 128) << 5 | b * 31 / 128;
            (api.fill_rect)(x as i16 * CELL, y as i16 * CELL, CELL as u16, CELL as u16, color as u16);
        }
    }
}

/// The first dot is the rocket, the others are its sparks.
fn fireworks(api: &Api, s: &mut State) {
    let burning = s.dots[1..].iter().any(|d| d.life > 0);
    let r = &mut s.dots[0];
    if r.life > 0 {
        r.x += r.vx;
        r.y += r.vy;
        r.vy += 1;
        r.life -= 1;
        let (x, y) = (r.x / 16, r.y / 16);
        dot(api, r, x, y, 2, 0xFFFF);
        if r.life == 0 {
            dot(api, r, -1, -1, 0, 0);
            let (x, y) = (r.x, r.y);
            s.color = COLORS[s.rng.below(COLORS.len() as u32) as usize];
            for d in &mut s.dots[1..] {
                let (a, far) = (s.rng.below(32) as i32, 8 + s.rng.below(22) as i32);
                *d = Dot { x, y, vx: (sine(a) * far / 64) as i16, vy: (sine(a + 8) * far / 64) as i16 - 6, life: 18 + s.rng.below(22) as i16, was: (-1, 0) };
            }
        }
    } else if !burning {
        *r = Dot { x: 640 + s.rng.below(1280) as i16, y: 1900, vx: s.rng.below(17) as i16 - 8, vy: -62, life: 34 + s.rng.below(18) as i16, was: (-1, 0) };
    }
    for d in &mut s.dots[1..] {
        if d.life > 0 {
            d.life -= 1;
            d.x += d.vx;
            d.y += d.vy;
            d.vy += 1;
            let color = if d.life < 9 { s.color >> 1 & 0x7BEF } else { s.color };
            let (x, y) = if d.life == 0 { (-1, -1) } else { (d.x >> 4, d.y >> 4) };
            if !dot(api, d, x, y, 2, color) {
                d.life = 0;
            }
        }
    }
}
