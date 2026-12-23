//! SEARCH PLAN: how well will a team cover an area? Coverage is the length of all the tracks
//! times the sweep width, over the area. The chance to find something that's there is
//! 1 - e^-coverage, Koopman's formula for tracks that aren't perfectly even.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/form.rs"]
mod form;
use form::{tenths, Form};

/// People, tenths of an hour, tenths of a mile an hour, feet, acres.
static MOST: [u32; 5] = [99, 240, 50, 999, 9_999];

/// Coverage in thousandths, the chance in percent, and feet between tracks for one even pass.
pub fn plan(v: &[u32; 5]) -> Option<(u32, u32, u32)> {
    let [people, hours, speed, sweep, acres] = *v;
    // Hundredths of a mile, all together.
    let track = people * hours * speed;
    if track == 0 || acres == 0 {
        return None;
    }
    // A mile is 5280 feet and an acre 43560 square feet.
    let cover = (track as u64 * sweep as u64 * 40 / (33 * acres) as u64).min(20_000) as u32;
    // e^-c is (1 - c/1024 + ...) multiplied with itself ten times over.
    let one = 1u64 << 30;
    let c = ((cover as u64) << 20) / 1000;
    let mut left = one - c + (c * c >> 31);
    for _ in 0..10 {
        left = left * left >> 30;
    }
    let chance = ((one - left) * 100 + one / 2 >> 30) as u32;
    Some((cover, chance, (acres * 825 + track / 2) / track))
}

struct State {
    form: Form<5>,
    full: bool,
    dirty: bool,
}

const EMPTY: State = State { form: Form::new([6, 20, 10, 60, 80]), full: true, dirty: true };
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
        title(api, b"SEARCH PLAN", b"");
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    let v = &s.form.v;
    for (i, name) in [b"SEARCHERS" as &[u8], b"HOURS", b"MILES AN HOUR", b"SWEEP WIDTH, FEET", b"AREA, ACRES"].into_iter().enumerate() {
        let value = if matches!(i, 1 | 2) { tenths(api, v[i], b"") } else { Line::new().n(api, v[i]) };
        s.form.show(api, i, 15 + i as i16 * 13, name, value.as_bytes());
    }
    (api.fill_rect)(0, 81, W as u16, 47, p.bg);
    let Some((cover, chance, apart)) = plan(v) else {
        text(api, 8, 88, b"NO TIME, SPEED OR AREA", p.warn, p.bg, F6);
        return;
    };
    let color = if chance >= 60 { p.ok } else if chance >= 30 { p.warn } else { p.alert };
    text(api, 8, 83, Line::new().n(api, chance).s(b"%").as_bytes(), color, p.bg, F9);
    text(api, 50, 87, b"CHANCE TO FIND IT", p.text, p.bg, F6);
    (api.fill_rect)(8, 102, 144, 3, p.card_hi);
    (api.fill_rect)(8, 102, (chance * 144 / 100) as u16, 3, color);
    text(api, 8, 107, b"COVERAGE", p.dim, p.bg, F6);
    text_right(api, 152, 107, tenths(api, (cover + 50) / 100, b"").as_bytes(), p.text, p.bg, F6);
    text(api, 8, 117, b"TRACKS APART", p.dim, p.bg, F6);
    text_right(api, 152, 117, Line::new().n(api, apart).s(b" FT").as_bytes(), p.text, p.bg, F6);
}
