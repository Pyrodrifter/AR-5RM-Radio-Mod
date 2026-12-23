//! SUN AND MOON: sunrise, sunset and the moon for any day, at the position in SETTINGS. The
//! radio has no calendar, so the day is chosen with the arrows.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult, SETTING_COORD_NOT_SET};
use game_kit::*;

#[path = "../../folder/trig.rs"]
mod trig;
use trig::{acos, atan2, cos, less, sin, sqrt, turn, whole};

const MOON_X: i16 = 134;
const MOON_Y: i16 = 62;
const MOON_R: i16 = 19;

struct State {
    year: i32,
    /// 0 is January.
    month: i32,
    day: i32,
    place: Option<(f32, f32)>,
    /// Hours from UTC.
    zone: i32,
    dirty: bool,
}

static mut STATE: State = State { year: 2027, month: 0, day: 1, place: None, zone: -5, dirty: true };

fn month_days(year: i32, month: i32) -> i32 {
    match month {
        1 if year % 4 == 0 => 29,
        1 => 28,
        3 | 5 | 8 | 10 => 30,
        _ => 31,
    }
}

/// Days from noon UTC on 2000-01-01 to noon UTC on this day.
pub fn days(year: i32, month: i32, day: i32) -> i32 {
    let years = year - 2000;
    let mut n = years * 365 + (years + 3) / 4 + day - 1;
    for m in 0..month {
        n += month_days(year, m);
    }
    n
}

pub enum Sun {
    Up,
    Down,
    /// Minutes after midnight UTC for sunrise and sunset; either can be a day off.
    Times(i32, i32),
}

/// Good to about two minutes.
pub fn sun(n: i32, lat: f32, lon: f32) -> Sun {
    // Noon where the sun is highest over this place.
    let t = n as f32 - lon / 360.0;
    let g = 357.529 + 0.985_600_3 * t;
    let q = turn(280.459 + 0.985_647_4 * t);
    let along = q + 1.915 * sin(g);
    let across = atan2(0.917_5 * sin(along), cos(along));
    let fast = turn(q - across + 180.0) - 180.0;
    let tilt = 0.397_77 * sin(along);
    let level = sqrt(1.0 - tilt * tilt);
    // The top of the sun shows, lifted by the air, at 0.833 degrees below the horizon.
    let c = (-0.014_54 - sin(lat) * tilt) / (cos(lat) * level);
    if !less(c, 1.0) {
        return Sun::Down;
    }
    if !less(-1.0, c) {
        return Sun::Up;
    }
    let half = acos(c) * 4.0;
    let noon = 720.0 - (lon + fast) * 4.0;
    let near = |v: f32| whole(v + 10_000.5) - 10_000;
    Sun::Times(near(noon - half), near(noon + half))
}

/// How far the moon is ahead of the sun, 0..360, with 180 a full moon.
pub fn moon(n: i32) -> f32 {
    let t = n as f32;
    let d = turn(297.850 + 12.190_749 * t);
    let m = turn(357.529 + 0.985_600_3 * t);
    let a = turn(134.963 + 13.064_993 * t);
    let d2 = d + d;
    let mut ahead = d;
    // Its uneven way around the earth, and the sun's pull on it.
    for (size, of) in [(6.289, a), (-2.100, m), (1.274, d2 - a), (0.658, d2), (0.214, a + a)] {
        ahead += size * sin(of);
    }
    turn(ahead)
}

/// The lit part in percent.
pub fn lit(ahead: f32) -> u32 {
    whole((1.0 - cos(ahead)) * 50.0 + 0.5) as u32
}

/// In whole degrees. The four named days are half a day either side.
fn phase(ahead: u32) -> &'static [u8] {
    static NAMES: [&[u8]; 8] = [
        b"NEW MOON", b"WAXING CRESCENT", b"FIRST QUARTER", b"WAXING GIBBOUS", b"FULL MOON", b"WANING GIBBOUS",
        b"LAST QUARTER", b"WANING CRESCENT",
    ];
    let near = ahead + 6;
    NAMES[(near / 90 * 2 + u32::from(near % 90 > 12)) as usize % 8]
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            let (lat, lon) = ((api.settings_get)(5) as i32, (api.settings_get)(6) as i32);
            s.place = None;
            if lat != SETTING_COORD_NOT_SET && lon != SETTING_COORD_NOT_SET {
                s.place = Some((lat as f32 / 100_000.0, lon as f32 / 100_000.0));
                // Each 15 degrees is an hour; summer time is up to the * and # keys.
                s.zone = (lon + 18_750_000) / 1_500_000 - 12;
            }
            s.dirty = true;
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS | REPEAT } => key(s, id),
        AppEvent::Draw if s.dirty => {
            s.dirty = false;
            draw(api, s);
        }
        _ => {}
    }
    AppResult::Continue
}

fn key(s: &mut State, id: u8) {
    match id {
        KEY_UP => s.day += 1,
        KEY_DOWN => s.day -= 1,
        6 => s.month += 1,
        4 => s.month -= 1,
        KEY_POUND => s.zone = (s.zone + 1).min(14),
        KEY_STAR => s.zone = (s.zone - 1).max(-12),
        _ => return,
    }
    if s.day == 0 {
        s.month -= 1;
    } else if matches!(id, KEY_UP) && s.day > month_days(s.year, s.month) {
        s.month += 1;
        s.day = 1;
    }
    let years = s.month.div_euclid(12);
    s.month -= years * 12;
    s.year = (s.year + years).clamp(2020, 2060);
    let last = month_days(s.year, s.month);
    if s.day == 0 || s.day > last {
        s.day = last;
    }
    s.dirty = true;
}

fn clock(api: &Api, y: i16, name: &[u8], minutes: i32) {
    let p = pal();
    let m = minutes.rem_euclid(1440) as u32;
    let hour = (m / 60 + 11) % 12 + 1;
    let line = Line::new().n(api, hour).s(if m % 60 < 10 { b":0" } else { b":" }).n(api, m % 60);
    text(api, 8, y, name, p.dim, p.bg, F6);
    text_right(api, 88, y, line.as_bytes(), p.text, p.bg, F6);
    text(api, 92, y, if m < 720 { b"AM" } else { b"PM" }, p.dim, p.bg, F6);
}

fn draw(api: &Api, s: &State) {
    let p = pal();
    (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
    let zone = Line::new().s(if s.zone < 0 { b"UTC-" } else { b"UTC+" }).n(api, s.zone.unsigned_abs());
    title(api, b"SUN AND MOON", zone.as_bytes());
    const MONTHS: &[u8; 36] = b"JANFEBMARAPRMAYJUNJULAUGSEPOCTNOVDEC";
    let date = Line::new().s(&MONTHS[s.month as usize * 3..][..3]).s(b" ").n(api, s.day as u32).s(b" ").n(api, s.year as u32);
    text(api, 8, 17, date.as_bytes(), p.accent, p.bg, F9);
    let n = days(s.year, s.month, s.day);
    match s.place.map(|(lat, lon)| sun(n, lat, lon)) {
        None => {
            text(api, 8, 40, b"SET YOUR POSITION", p.dim, p.bg, F6);
            text(api, 8, 52, b"FOR THE SUN", p.dim, p.bg, F6);
        }
        Some(Sun::Up) => {
            text(api, 8, 40, b"SUN UP ALL DAY", p.text, p.bg, F6);
        }
        Some(Sun::Down) => {
            text(api, 8, 40, b"NO SUN TODAY", p.text, p.bg, F6);
        }
        Some(Sun::Times(rise, set)) => {
            for (y, name, at) in [(38, &b"SUNRISE"[..], rise), (50, b"NOON", (rise + set) / 2), (62, b"SUNSET", set)] {
                clock(api, y, name, at + s.zone * 60);
            }
            let long = (set - rise) as u32;
            text(api, 8, 74, b"DAYLIGHT", p.dim, p.bg, F6);
            let line = Line::new().n(api, long / 60).s(b"H ").n(api, long % 60).s(b"M");
            text_right(api, 106, 74, line.as_bytes(), p.text, p.bg, F6);
        }
    }
    let ahead = moon(n);
    // Growing, the right side is lit; after full moon, the left. South of the equator it's
    // the other way round.
    let left = less(ahead, 180.0) == s.place.is_some_and(|(lat, _)| less(lat, 0.0));
    let edge = cos(ahead);
    for dy in -MOON_R..=MOON_R {
        let w = sqrt((MOON_R * MOON_R - dy * dy) as f32);
        let half = whole(w + 0.5) as i16;
        (api.fill_rect)(MOON_X - half, MOON_Y + dy, half as u16 * 2 + 1, 1, p.card_hi);
        let inner = whole(w * edge + 100.5) as i16 - 100;
        if half > inner && lit(ahead) > 0 {
            (api.fill_rect)(MOON_X + if left { -half } else { inner }, MOON_Y + dy, (half - inner) as u16 + 1, 1, p.text);
        }
    }
    let degrees = whole(ahead + 0.5) as u32;
    text(api, 8, 90, phase(degrees), p.text, p.bg, F6);
    let line = Line::new().n(api, lit(ahead)).s(b"%");
    text_right(api, W - 8, 90, line.as_bytes(), p.accent, p.bg, F6);
    // 12.2 degrees a day.
    let wait = ((540 - degrees) % 360 * 10 + 61) / 122;
    let line = match wait {
        0 | 30 => Line::new().s(b"FULL TODAY"),
        1 => Line::new().s(b"FULL IN 1 DAY"),
        _ => Line::new().s(b"FULL IN ").n(api, wait).s(b" DAYS"),
    };
    text(api, 8, 102, line.as_bytes(), p.dim, p.bg, F6);
    text_right(api, W - 8, 102, b"* # HOUR", p.dim, p.bg, F6);
    text(api, 8, H - 11, b"ARROWS DAY  4 6 MONTH", p.dim, p.bg, F6);
}
