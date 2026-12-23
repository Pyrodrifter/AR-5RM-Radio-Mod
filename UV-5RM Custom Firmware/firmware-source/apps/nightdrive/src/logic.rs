//! NIGHT DRIVE: a dark road, other cars, and the clock. Every checkpoint gives more time.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const STEP: u32 = 200;
/// The road is drawn in bands of two dots, and each band in cells of two dots.
const BANDS: i32 = 38;
const CELLS: i32 = W as i32 / 2;
const SKY: i16 = H - BANDS as i16 * 2;
/// How far one sees.
const FAR: i32 = 1600;
const CARS: usize = 4;
const FAST: i32 = 120;
const CHECK: u32 = 14_000;

#[derive(Clone, Copy)]
struct Car {
    /// How far ahead, and where on the road: -22 to 22.
    z: i32,
    x: i32,
    speed: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    Play,
    Over,
}

struct State {
    phase: Phase,
    /// Distance, and the way to the next checkpoint.
    far: u32,
    next: u32,
    speed: i32,
    /// In sixteenths.
    x: i32,
    curve: i32,
    want: i32,
    bend: u32,
    cars: [Car; CARS],
    /// Tenths of a millisecond left.
    clock: u32,
    crash: u32,
    checks: u32,
    note: u32,
    shown: (u32, u32),
    held: Held,
    time: u32,
    rng: Rng,
    full: bool,
}

const CAR: Car = Car { z: 0, x: 0, speed: 0 };
static mut STATE: State = State {
    phase: Phase::Ready, far: 0, next: CHECK, speed: 0, x: 0, curve: 0, want: 0, bend: 0, cars: [CAR; CARS], clock: 0, crash: 0, checks: 0,
    note: 0, shown: (0, 0), held: Held::new(), time: 0, rng: Rng::new(), full: true,
};

/// For the tests: distance, speed, place, the cars, checkpoints, and if you drive.
#[allow(dead_code)]
pub fn now() -> (u32, i32, i32, [(i32, i32); CARS], u32, bool, i32) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    (s.far, s.speed, s.x / 16, s.cars.map(|c| (c.z, c.x)), s.checks, s.phase == Phase::Play, s.curve)
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            s.rng.seed(api);
            fresh(s);
            (api.set_backlight_hold)(true);
        }
        AppEvent::Leave => (api.set_backlight_hold)(false),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind } => {
            s.held.update(id, kind);
            if kind == PRESS {
                match s.phase {
                    Phase::Ready => (s.phase, s.full) = (Phase::Play, true),
                    Phase::Over if id == KEY_MENU => fresh(s),
                    _ => {}
                }
            }
        }
        AppEvent::Tick { dt_100us } if s.phase == Phase::Play => {
            s.time = (s.time + dt_100us).min(STEP * 4);
            while s.time >= STEP && s.phase == Phase::Play {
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
    (s.phase, s.far, s.next, s.speed, s.x, s.curve, s.want, s.bend) = (Phase::Ready, 0, CHECK, 0, 0, 0, 0, 200);
    (s.clock, s.crash, s.checks, s.note, s.time, s.full) = (45 * 10_000, 0, 0, 0, 0, true);
    s.held.clear();
    for i in 0..CARS {
        s.cars[i] = car(&mut s.rng, 500 + i as i32 * 400);
    }
}

fn car(rng: &mut Rng, z: i32) -> Car {
    Car { z, x: rng.below(3) as i32 * 18 - 18, speed: 30 + rng.below(35) as i32 }
}

fn step(s: &mut State) {
    s.clock = s.clock.saturating_sub(STEP);
    s.note = s.note.saturating_sub(1);
    if s.clock == 0 {
        (s.phase, s.full) = (Phase::Over, true);
        return;
    }
    if s.crash > 0 {
        s.crash -= 1;
        s.speed = 0;
        return;
    }
    // It drives by itself, faster and faster. 8 brakes.
    let brake = s.held.has(8) || s.held.has(KEY_DOWN);
    let off = s.x.abs() > 25 * 16;
    let most = if off { 40 } else { FAST };
    s.speed = if brake { (s.speed - 4).max(0) } else if s.speed > most { s.speed - 4 } else { (s.speed + 1).min(most) };
    let turn = s.held.has(6) as i32 - s.held.has(4) as i32;
    // The bend pushes the car outwards.
    s.x = (s.x + turn * (6 + s.speed / 10) - s.curve * s.speed / 160).clamp(-38 * 16, 38 * 16);
    let on = s.speed as u32 / 6;
    s.far += on;
    s.bend = s.bend.saturating_sub(1);
    if s.bend == 0 {
        s.want = s.rng.below(9) as i32 * 2 - 8;
        s.bend = 60 + s.rng.below(140);
    }
    if s.bend % 5 == 0 {
        s.curve += (s.want - s.curve).signum();
    }
    if s.far >= s.next {
        s.checks += 1;
        s.next += CHECK;
        s.clock += (22 - s.checks.min(12)) * 10_000;
        s.note = 60;
    }
    for i in 0..CARS {
        let c = &mut s.cars[i];
        let was = c.z;
        c.z -= (s.speed - c.speed) / 6;
        if was > 30 && c.z <= 44 && (c.x * 16 - s.x).abs() < 15 * 16 {
            s.crash = 45;
            c.z = 90;
        } else if c.z < 10 || c.z > FAR * 2 {
            let more = s.rng.below(300) as i32;
            *c = car(&mut s.rng, FAR + more);
        }
    }
}

/// A box of cells over the band being drawn.
fn put(cells: &mut [u16; CELLS as usize], from: i32, to: i32, color: u16) {
    for i in from.max(0)..to.min(CELLS) {
        cells[i as usize] = color;
    }
}

/// A car seen from behind: `row` counts its bands from the bottom, of `high`.
fn back(cells: &mut [u16; CELLS as usize], mid: i32, wide: i32, row: i32, high: i32, color: u16) {
    let (a, b) = (mid - wide / 2, mid - wide / 2 + wide);
    if row * 2 >= high {
        // The cabin with its window.
        put(cells, a + wide / 6, b - wide / 6, color);
        if row < high - 1 {
            put(cells, a + wide / 4, b - wide / 4, 0x2126);
        }
    } else {
        put(cells, a, b, if row == 0 { 0x0000 } else { color });
        if row == high / 4 + (high > 4) as i32 {
            let lamp = (wide / 5).max(1);
            put(cells, a, a + lamp, 0xF945);
            put(cells, b - lamp, b, 0xF945);
        }
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let full = core::mem::replace(&mut s.full, false);
    if full {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"NIGHT DRIVE", b"");
        // Stars and a glow where the road ends.
        for i in 0..24i16 {
            (api.fill_rect)(i * 53 % 157, 28 + i * i * 5 % 19, 1, 1, if i % 4 == 0 { p.text } else { p.dim });
        }
        (api.fill_rect)(0, SKY - 3, W as u16, 3, 0x18E5);
        s.shown = (u32::MAX, u32::MAX);
    }
    if full || s.phase == Phase::Play {
        road(api, s);
        let (secs, tenths) = (s.clock / 10_000, s.far / 3000);
        if (secs, tenths) != s.shown {
            s.shown = (secs, tenths);
            (api.fill_rect)(0, 16, W as u16, 11, p.bg);
            text(api, 6, 16, Line::new().s(b"TIME ").n(api, secs).as_bytes(), if secs < 10 { p.alert } else { p.text }, p.bg, F6);
            text_right(api, 154, 16, Line::new().n(api, tenths / 10).s(b".").n(api, tenths % 10).s(b" MILES").as_bytes(), p.text, p.bg, F6);
        }
        if s.note > 0 {
            text_center(api, W / 2, 30, b"CHECKPOINT", if s.note > 1 { p.ok } else { p.bg }, p.bg, F6);
        }
    }
    if full {
        let tenths = s.far / 3000;
        let line = Line::new().n(api, tenths / 10).s(b".").n(api, tenths % 10).s(b" MILES");
        match s.phase {
            Phase::Ready => panel(api, &[(b"4 AND 6 STEER", p.text), (b"8 BRAKES", p.text), (b"ANY KEY STARTS", p.dim)]),
            Phase::Over => panel(api, &[(b"OUT OF TIME", p.warn), (line.as_bytes(), p.text), (b"MENU AGAIN", p.dim)]),
            Phase::Play => {}
        }
    }
}

fn road(api: &Api, s: &State) {
    let mut cells = [0u16; CELLS as usize];
    for band in 0..BANDS {
        let d = band + 3;
        let z = FAR / d;
        // Bends grow with the distance, and the car's place with nearness.
        let mid = |d: i32| {
            let up = BANDS + 2 - d;
            CELLS / 2 + s.curve * up * up / 170 - s.x * d / (16 * 40)
        };
        let lit = (s.far as i32 + z) / 64 % 2 == 0;
        let half = 1 + d * 3 / 4;
        let c = mid(d);
        put(&mut cells, 0, CELLS, if lit { 0x0943 } else { 0x08E2 });
        put(&mut cells, c - half, c + half, 0x3186);
        let edge = 1 + d / 14;
        let color = if lit { 0xFFFF } else { 0xC104 };
        put(&mut cells, c - half, c - half + edge, color);
        put(&mut cells, c + half - edge, c + half, color);
        if lit {
            for lane in [-9, 9] {
                let x = c + lane * d / 40;
                put(&mut cells, x, x + 1 + d / 30, 0xB5B6);
            }
        }
        // The other cars, from far to near.
        let mut last = i32::MAX;
        for _ in 0..CARS {
            let Some((i, car)) = s.cars.iter().enumerate().filter(|(_, c)| c.z < last && c.z >= 36 && c.z < FAR / 3).max_by_key(|(_, c)| c.z) else { break };
            last = car.z;
            let at = FAR / car.z;
            let (wide, high) = ((at * 15 / 40).max(2), (at * 9 / 40).max(2));
            let row = at - d;
            if (0..high).contains(&row) {
                back(&mut cells, mid(at) + car.x * at / 40, wide, row, high, [0x04DF, 0xFD20, 0x9CF3, 0x7BEF][i]);
            }
        }
        // Yours. It shakes after a crash.
        let row = BANDS - 2 - band;
        if (0..10).contains(&row) {
            let shake = if s.crash > 0 { (s.crash as i32 / 2 % 3) - 1 } else { 0 };
            back(&mut cells, CELLS / 2 + shake, 16, row, 10, 0xE8E4);
        }
        let mut from = 0;
        while from < CELLS {
            let color = cells[from as usize];
            let mut to = from + 1;
            while to < CELLS && cells[to as usize] == color {
                to += 1;
            }
            (api.fill_rect)(from as i16 * 2, SKY + band as i16 * 2, (to - from) as u16 * 2, 2, color);
            from = to;
        }
    }
}
