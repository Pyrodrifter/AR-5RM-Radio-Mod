//! LIGHT: the screen as a lamp: white, red to keep your eyes used to the dark, amber,
//! green, a slow blink, and SOS. It keeps the backlight on.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const WHITE: u16 = 0xFFFF;
/// Name, color, and what it blinks: a 1 is 200 ms of light.
static LAMPS: [(&[u8], u16, &[u8]); 6] = [
    (b"1 WHITE", WHITE, b"1"),
    (b"2 RED", 0xF800, b"1"),
    (b"3 AMBER", 0xFD20, b"1"),
    (b"4 GREEN", 0x07E0, b"1"),
    (b"5 BLINK", WHITE, b"1110000000"),
    (b"6 SOS", WHITE, b"1010100011101110111000101010000000"),
];
const STEP: u32 = 2_000;
/// How long the name shows after a key.
const NAME: u32 = 20_000;

struct State {
    lamp: usize,
    time: u32,
    named: bool,
    on: bool,
    dirty: bool,
}

static mut STATE: State = State { lamp: 0, time: 0, named: true, on: true, dirty: true };

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    let n = LAMPS.len();
    match ev {
        AppEvent::Enter => {
            choose(s, 0);
            (api.set_backlight_hold)(true);
        }
        AppEvent::Leave => (api.set_backlight_hold)(false),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS } => match id {
            KEY_UP => choose(s, (s.lamp + n - 1) % n),
            KEY_DOWN | KEY_MENU => choose(s, (s.lamp + 1) % n),
            1..=6 => choose(s, id as usize - 1),
            _ => {}
        },
        AppEvent::Tick { dt_100us } => {
            s.time = s.time.saturating_add(dt_100us);
            let blinks = LAMPS[s.lamp].2;
            let on = blinks[(s.time / STEP) as usize % blinks.len()] == b'1';
            let named = s.time < NAME;
            s.dirty |= on != s.on || named != s.named;
            (s.on, s.named) = (on, named);
        }
        AppEvent::Draw if s.dirty => {
            s.dirty = false;
            let (name, color, _) = LAMPS[s.lamp];
            let color = if s.on { color } else { 0 };
            (api.fill_rect)(0, 0, W as u16, H as u16, color);
            if s.named {
                let ink = if s.on { 0 } else { 0x8410 };
                text_center(api, W / 2, 52, name, ink, color, F9);
                text_center(api, W / 2, H - 14, b"1-6 OR ARROWS", ink, color, F6);
            }
        }
        _ => {}
    }
    AppResult::Continue
}

fn choose(s: &mut State, lamp: usize) {
    *s = State { lamp, time: 0, named: true, on: true, dirty: true };
}
