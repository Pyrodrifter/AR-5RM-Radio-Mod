//! COAX: how much of your power a cable loses on the way to the antenna.

use app_theme::{row, title};
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

/// Tenths of a dB for 100 feet at 50, 146 and 440 MHz. From Universal Radio's table of
/// typical losses; LMR-600 from Santa Clara County ARES.
static CABLES: [(&[u8], [u8; 3]); 7] = [
    (b"RG-58", [41, 61, 104]),
    (b"RG-8X", [21, 45, 81]),
    (b"LMR-200", [23, 39, 69]),
    (b"LMR-240", [17, 30, 52]),
    (b"RG-213", [15, 28, 51]),
    (b"LMR-400", [9, 15, 27]),
    (b"LMR-600", [5, 10, 17]),
];
static BANDS: [&[u8]; 3] = [b"50 MHZ", b"146 MHZ", b"440 MHZ"];

struct State {
    cable: usize,
    band: usize,
    feet: u32,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State { cable: 0, band: 1, feet: 50, full: true, dirty: true };

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    let n = CABLES.len();
    match ev {
        AppEvent::Enter => *s = State { cable: 0, band: 0, feet: 50, full: true, dirty: true },
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: KEY_UP, kind: PRESS | REPEAT } => pick(s, (s.cable + n - 1) % n),
        AppEvent::Key { id: KEY_DOWN, kind: PRESS | REPEAT } => pick(s, (s.cable + 1) % n),
        AppEvent::Key { id, kind: PRESS } => {
            match id {
                KEY_MENU => {
                    s.band = (s.band + 1) % BANDS.len();
                    s.full = true;
                }
                KEY_POUND => s.feet /= 10,
                0..=9 if s.feet < 100 => s.feet = s.feet * 10 + id as u32,
                _ => {}
            }
            s.dirty = true;
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn pick(s: &mut State, cable: usize) {
    s.cable = cable;
    s.dirty = true;
}

/// What's left of 65536 after a loss in hundredths of a dB.
fn left(mut loss: u32) -> u32 {
    let mut v = 65_536;
    // 1 dB, 0.1 dB and 0.01 dB.
    for (step, keeps) in [(100, 52_057), (10, 64_044), (1, 65_385)] {
        while loss >= step {
            v = (v * keeps + 32_768) >> 16;
            loss -= step;
        }
    }
    v
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"COAX", BANDS[s.band]);
        text(api, 4, H - 22, b"0-9 FEET  # RUB OUT", p.dim, p.bg, F6);
        text(api, 4, H - 11, b"ARROWS CABLE  MENU BAND", p.dim, p.bg, F6);
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    let (name, rates) = CABLES[s.cable];
    let bg = row(api, 17, 24, true);
    text(api, 10, 20, name, p.text, bg, F9);
    text_right(api, 150, 24, Line::new().n(api, s.feet).s(b" FT").as_bytes(), p.accent, bg, F6);
    let loss = (rates[s.band] as u32 * s.feet + 5) / 10;
    let share = left(loss);
    let tenths = (rates[s.band] as u32 * s.feet + 50) / 100;
    (api.fill_rect)(0, 44, W as u16, 58, p.bg);
    let db = Line::new().s(b"LOSS ").n(api, tenths / 10).s(&[b'.', b'0' + (tenths % 10) as u8]).s(b" DB");
    text(api, 10, 46, db.as_bytes(), p.dim, p.bg, F6);
    text(api, 10, 60, b"AT THE ANTENNA", p.dim, p.bg, F6);
    let x = text(api, 10, 71, Line::new().n(api, (share * 100 + 32_768) >> 16).s(b"%").as_bytes(), p.accent, p.bg, F9);
    // Of the 5 W that the radio makes.
    let watts = (share * 50 + 32_768) >> 16;
    let line = Line::new().n(api, watts / 10).s(&[b'.', b'0' + (watts % 10) as u8]).s(b" OF 5 WATTS");
    text(api, x + 9, 76, line.as_bytes(), p.text, p.bg, F6);
    (api.fill_rect)(10, 93, 140, 6, p.card_hi);
    (api.fill_rect)(10, 93, (share * 140 >> 16) as u16, 6, if share > 49_152 { p.ok } else if share > 32_768 { p.warn } else { p.alert });
}
