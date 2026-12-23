//! CROSS FIX: a direction from two places gives one point on the map. Type how far apart the
//! places are, which way the second lies from the first, and the bearing you got at each.
//! The distances come out in the unit of the first one.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/form.rs"]
mod form;
#[allow(dead_code)]
#[path = "../../folder/trig.rs"]
mod trig;
use form::{tenths, Form};
use trig::{cos, less, sin, whole};

/// The distance in tenths, and three directions in degrees.
static MOST: [u32; 4] = [9_999, 360, 360, 360];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fix {
    /// How far it is from both places, in tenths. The last is true if the lines cross at a
    /// good angle, 30 degrees or more.
    At(u32, u32, bool),
    /// The lines run side by side, or cross behind you.
    Never,
}

pub fn fix(v: &[u32; 4]) -> Fix {
    let [base, way, a, b] = v.map(|x| x as f32);
    let across = sin(a - b);
    let size = if less(across, 0.0) { -across } else { across };
    if less(size, 0.03) {
        return Fix::Never;
    }
    let (from_a, from_b) = (base * sin(way - b) / across, base * sin(way - a) / across);
    if less(from_a, 0.0) || less(from_b, 0.0) || less(99_999.0, from_a) || less(99_999.0, from_b) {
        return Fix::Never;
    }
    Fix::At(whole(from_a + 0.5) as u32, whole(from_b + 0.5) as u32, !less(size, 0.5))
}

struct State {
    form: Form<4>,
    full: bool,
    dirty: bool,
}

const EMPTY: State = State { form: Form::new([10, 90, 45, 315]), full: true, dirty: true };
static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => *s = EMPTY,
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: SINGLE } => {
            s.form.press(if id == KEY_MENU { KEY_DOWN } else { id }, &MOST);
            s.dirty = true;
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"CROSS FIX", b"");
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    let v = &s.form.v;
    for (i, name) in [b"A TO B: DISTANCE" as &[u8], b"A TO B: DIRECTION", b"BEARING AT A", b"BEARING AT B"].into_iter().enumerate() {
        let value = if i == 0 { tenths(api, v[0], b"") } else { Line::new().n(api, v[i]) };
        s.form.show(api, i, 15 + i as i16 * 13, name, value.as_bytes());
    }
    (api.fill_rect)(0, 68, W as u16, 60, p.bg);
    let Fix::At(from_a, from_b, good) = fix(v) else {
        text(api, 6, 76, b"THE LINES DON'T", p.warn, p.bg, F6);
        text(api, 6, 88, b"CROSS AHEAD", p.warn, p.bg, F6);
        return;
    };
    for (y, name, far) in [(70, b"A" as &[u8], from_a), (93, b"B", from_b)] {
        text(api, 6, y + 4, name, p.dim, p.bg, F6);
        text(api, 18, y, tenths(api, far, b"").as_bytes(), p.accent, p.bg, F9);
    }
    let (word, color): (&[u8], u16) = if good { (b"GOOD ANGLE", p.ok) } else { (b"POOR ANGLE", p.warn) };
    text(api, 6, 116, word, color, p.bg, F6);
    // A map: A, B and the crossing, as large as fits. North is up.
    let (sa, ca) = (sin(v[2] as f32), cos(v[2] as f32));
    let (sw, cw) = (sin(v[1] as f32), cos(v[1] as f32));
    let (a, base) = (from_a as f32, v[0] as f32);
    let xs = [0.0, base * sw, a * sa];
    let ys = [0.0, -base * cw, -a * ca];
    let span = |v: &[f32; 3]| {
        let (mut lo, mut hi) = (v[0], v[0]);
        for &x in &v[1..] {
            if less(x, lo) { lo = x; }
            if less(hi, x) { hi = x; }
        }
        (lo, hi - lo)
    };
    let ((x0, dx), (y0, dy)) = (span(&xs), span(&ys));
    let size = if less(dx, dy) { dy } else { dx };
    let scale = 46.0 / if less(size, 1.0) { 1.0 } else { size };
    let at = |i: usize| {
        (106 + whole((xs[i] - x0) * scale + (46.0 - dx * scale) / 2.0) as i16, 75 + whole((ys[i] - y0) * scale + (46.0 - dy * scale) / 2.0) as i16)
    };
    (api.fill_rect)(100, 70, 58, 57, p.card);
    let (pa, pb, hit) = (at(0), at(1), at(2));
    (api.draw_line)(pa.0, pa.1, pb.0, pb.1, p.line);
    (api.draw_line)(pa.0, pa.1, hit.0, hit.1, p.text);
    (api.draw_line)(pb.0, pb.1, hit.0, hit.1, p.text);
    for (q, color) in [(pa, p.text), (pb, p.dim), (hit, p.accent)] {
        (api.fill_rect)(q.0 - 2, q.1 - 2, 5, 5, color);
    }
}
