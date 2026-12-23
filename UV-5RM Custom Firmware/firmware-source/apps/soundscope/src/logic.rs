//! SOUND SCOPE: how loud the sound on the home screen's channel is, drawn from left to right
//! as it plays. Useful to compare microphones and to see quiet or clipped speech. The chip
//! gives a level in dB, and the picture fits itself to what it has seen. Receive only.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/listen.rs"]
mod listen;
use listen::bus;

/// The sound level going into the audio part, in dB, in the low 7 bits.
const R_LEVEL: u8 = 0x6F;
const X: i16 = 8;
const N: i16 = 144;
const MID: i16 = 66;
const HALF: u16 = 30;
/// The least that fills the picture, so steady noise stays small.
const SPAN: u16 = 18;

struct State {
    at: i16,
    now: u16,
    low: u16,
    high: u16,
    /// Loudest since MENU, over the quietest.
    peak: u16,
    open: bool,
    hold: bool,
    wait: u32,
    full: bool,
    numbers: bool,
}

const EMPTY: State = State {
    at: 0, now: 0, low: u16::MAX, high: 0, peak: 0, open: false, hold: false, wait: 0, full: true, numbers: true,
};
static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            *s = EMPTY;
            listen::listen(api);
        }
        AppEvent::Leave => listen::stop(api),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: KEY_MENU | 5, kind: SINGLE } => {
            s.hold = !s.hold;
            if !s.hold {
                *s = State { open: s.open, ..EMPTY };
            }
            s.numbers = true;
        }
        AppEvent::Tick { dt_100us } => tick(api, s, dt_100us),
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

/// Half the height of a line for this level.
fn tall(s: &State, level: u16) -> u16 {
    let span = (s.high - s.low).max(SPAN);
    (level.saturating_sub(s.low) * HALF / span).min(HALF)
}

fn tick(api: &Api, s: &mut State, dt: u32) {
    let open = (api.squelch_open)();
    if open != s.open {
        s.open = open;
        listen::status(api, 18, open);
    }
    s.wait += dt;
    if s.wait >= 5_000 {
        s.wait = 0;
        s.numbers = true;
    }
    if s.hold || s.full {
        return;
    }
    let p = pal();
    // With the squelch closed the sound is off, whatever the chip measures.
    let level = if open { bus::read(R_LEVEL) & 0x7F } else { 0 };
    s.now = 0;
    let mut half = 0;
    if open {
        s.low = s.low.min(level);
        s.high = s.high.max(level);
        s.now = level - s.low;
        s.peak = s.peak.max(s.now);
        half = tall(s, level);
    }
    let x = X + s.at;
    (api.fill_rect)(x, MID - HALF as i16, 1, HALF * 2 + 1, p.bg);
    let color = if half * 10 >= HALF * 9 { p.warn } else { p.accent };
    (api.fill_rect)(x, MID - half as i16, 1, half * 2 + 1, if open { color } else { p.line });
    s.at = (s.at + 1) % N;
    // The gap that moves ahead of the new part.
    (api.fill_rect)(X + s.at, MID - HALF as i16, 1, HALF * 2 + 1, p.card_hi);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"SOUND SCOPE", b"");
        listen::status(api, 18, s.open);
        s.numbers = true;
    }
    if core::mem::replace(&mut s.numbers, false) {
        (api.fill_rect)(8, 101, 150, 26, p.bg);
        let now = Line::new().s(b"NOW ").n(api, s.now as u32).s(b" DB");
        let peak = Line::new().s(b"LOUDEST ").n(api, s.peak as u32).s(b" DB");
        text(api, 8, 102, now.as_bytes(), p.text, p.bg, F6);
        text_right(api, 152, 102, peak.as_bytes(), p.text, p.bg, F6);
        text(api, 8, H - 11, if s.hold { b"MENU GO ON" } else { b"MENU HOLD " }, p.dim, p.bg, F6);
    }
}
