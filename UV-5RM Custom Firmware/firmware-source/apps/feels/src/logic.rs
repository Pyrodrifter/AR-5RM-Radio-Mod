//! FEELS LIKE: wind chill in the cold and heat index in the heat, with the US weather
//! service's formulas and warnings.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/form.rs"]
mod form;
#[allow(dead_code)]
#[path = "../../folder/trig.rs"]
mod trig;
#[path = "../../folder/wrap.rs"]
mod wrap;
use form::Form;
use trig::{less, sqrt, whole};

static MOST: [u32; 3] = [130, 110, 100];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Feel {
    Air,
    Chill(i32),
    Heat(i32),
}

fn round(x: f32) -> i32 {
    whole(if less(x, 0.0) { x - 0.5 } else { x + 0.5 })
}

/// Fahrenheit, miles an hour, percent.
pub fn feel(temp: i32, wind: u32, humid: u32) -> Feel {
    let (t, r) = (temp as f32, humid as f32);
    if temp <= 50 && wind > 3 {
        // The wind to the power of 0.16, from square roots: 0.16 is 2621 / 16384.
        let (mut root, mut v) = (wind as f32, 1.0);
        for bit in (0..14).rev() {
            root = sqrt(root);
            if 2621 >> bit & 1 != 0 {
                v *= root;
            }
        }
        return Feel::Chill(round(35.74 + 0.6215 * t + (0.4275 * t - 35.75) * v));
    }
    let easy = 0.5 * (t + 61.0 + (t - 68.0) * 1.2 + r * 0.094);
    if temp < 70 || less((easy + t) * 0.5, 80.0) {
        return Feel::Air;
    }
    let mut hi = -42.379 + 2.049_015_3 * t + r * (10.143_331 - 0.224_755_41 * t - 0.054_817_17 * r)
        + t * t * (r * (0.001_228_74 - 0.000_001_99 * r) - 0.006_837_83) + 0.000_852_82 * t * r * r;
    if humid < 13 && (80..=112).contains(&temp) {
        hi -= (13.0 - r) * 0.25 * sqrt((17 - (temp - 95).abs()).max(0) as f32 / 17.0);
    } else if humid > 85 && (80..=87).contains(&temp) {
        hi += (r - 85.0) * 0.1 * (87.0 - t) * 0.2;
    }
    Feel::Heat(round(hi))
}

struct State {
    form: Form<3>,
    below: bool,
    full: bool,
    dirty: bool,
}

const EMPTY: State = State { form: Form::new([30, 15, 50]), below: false, full: true, dirty: true };
static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => *s = EMPTY,
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: SINGLE } => {
            match id {
                KEY_STAR => s.below = !s.below,
                KEY_MENU => s.form.press(KEY_DOWN, &MOST),
                _ => s.form.press(id, &MOST),
            }
            s.dirty = true;
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn degrees(api: &Api, v: i32, unit: &[u8]) -> Line {
    let line = Line::new();
    if v < 0 { line.s(b"-") } else { line }.n(api, v.unsigned_abs()).s(unit)
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"FEELS LIKE", b"* IS -");
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    let [t, wind, humid] = s.form.v;
    // Nobody measures less than -60 outside.
    let temp = if s.below { -(t.min(60) as i32) } else { t as i32 };
    for (i, name) in [b"TEMPERATURE, F" as &[u8], b"WIND, MPH", b"HUMIDITY, %"].into_iter().enumerate() {
        let value = if i == 0 { degrees(api, temp, b"") } else { Line::new().n(api, s.form.v[i]) };
        s.form.show(api, i, 16 + i as i16 * 14, name, value.as_bytes());
    }
    (api.fill_rect)(0, 58, W as u16, 70, p.bg);
    let (name, v, words, color): (&[u8], i32, &[u8], u16) = match feel(temp, wind, humid) {
        Feel::Air => (b"AS IT IS", temp, b"NO WIND CHILL OR HEAT INDEX HERE", p.ok),
        Feel::Chill(v) if temp >= 32 => (b"WIND CHILL", v, b"NO FROSTBITE ABOVE FREEZING, BUT YOU CAN GET TOO COLD", p.ok),
        Feel::Chill(v) if v > -19 => (b"WIND CHILL", v, b"COVER YOUR SKIN", p.warn),
        Feel::Chill(v) => (b"WIND CHILL", v, b"SKIN CAN FREEZE IN 30 MINUTES OR LESS", p.alert),
        Feel::Heat(v) if v < 90 => (b"HEAT INDEX", v, b"CAUTION: YOU MAY TIRE FASTER", p.ok),
        Feel::Heat(v) if v < 103 => (b"HEAT INDEX", v, b"EXTREME CAUTION: CRAMPS AND HEAT STROKE POSSIBLE", p.warn),
        Feel::Heat(v) if v < 125 => (b"HEAT INDEX", v, b"DANGER: CRAMPS LIKELY, HEAT STROKE POSSIBLE", p.alert),
        Feel::Heat(v) => (b"HEAT INDEX", v, b"EXTREME DANGER: HEAT STROKE LIKELY", p.alert),
    };
    text(api, 8, 61, name, p.dim, p.bg, F6);
    text(api, 8, 72, degrees(api, v, b" F").as_bytes(), color, p.bg, F9);
    text_right(api, 152, 76, degrees(api, round((v - 32) as f32 / 1.8), b" C").as_bytes(), p.text, p.bg, F6);
    wrap::wrapped(api, 8, 94, 24, words, p.text, p.bg);
}
