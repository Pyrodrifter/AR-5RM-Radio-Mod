//! REACTION: press a key as soon as the screen goes green. Five tries, and their average.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const TRIES: usize = 5;
pub const GO: u16 = 0x0640;
const WAIT: u16 = 0xA000;

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// Before a try, and after the last.
    Ready,
    Wait,
    Go,
    Soon,
}

struct State {
    phase: Phase,
    /// Until it goes green.
    left: u32,
    /// When green was on the screen.
    since: u32,
    times: [u32; TRIES],
    n: usize,
    best: u32,
    rng: Rng,
    dirty: bool,
}

static mut STATE: State =
    State { phase: Phase::Ready, left: 0, since: 0, times: [0; TRIES], n: 0, best: 0, rng: Rng::new(), dirty: true };

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.phase = Phase::Ready;
            s.n = 0;
            s.best = 0;
            s.dirty = true;
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS } if id != KEY_EXIT => {
            let now = (api.uptime_100us)();
            match s.phase {
                Phase::Go if !s.dirty => {
                    let ms = now.wrapping_sub(s.since) / 10;
                    s.times[s.n] = ms;
                    s.n += 1;
                    if s.best == 0 || ms < s.best {
                        s.best = ms;
                    }
                    s.phase = Phase::Ready;
                }
                Phase::Wait | Phase::Go => s.phase = Phase::Soon,
                _ if id == KEY_MENU => {
                    s.rng.seed(api);
                    s.left = 15_000 + s.rng.below(35_000);
                    s.n %= TRIES;
                    s.phase = Phase::Wait;
                }
                _ => return AppResult::Continue,
            }
            s.dirty = true;
        }
        AppEvent::Tick { dt_100us } if s.phase == Phase::Wait => {
            s.left = s.left.saturating_sub(dt_100us);
            if s.left == 0 {
                s.phase = Phase::Go;
                s.dirty = true;
            }
        }
        AppEvent::Draw if s.dirty => {
            draw(api, s);
            s.dirty = false;
            s.since = (api.uptime_100us)();
        }
        _ => {}
    }
    AppResult::Continue
}

fn draw(api: &Api, s: &State) {
    let p = pal();
    let color = match s.phase {
        Phase::Go => GO,
        Phase::Wait => WAIT,
        _ => p.bg,
    };
    // The color first: it's what you wait for.
    (api.fill_rect)(0, 14, W as u16, H as u16 - 14, color);
    match s.phase {
        Phase::Go => return text_center(api, W / 2, 55, b"NOW!", 0, color, F9),
        Phase::Wait => {
            text_center(api, W / 2, 55, b"WAIT...", 0xFFFF, color, F9);
        }
        Phase::Soon => {
            text_center(api, W / 2, 48, b"TOO SOON", p.alert, color, F9);
            text_center(api, W / 2, H - 11, b"MENU TRY AGAIN", p.dim, color, F6);
        }
        Phase::Ready if s.n == 0 => {
            text_center(api, W / 2, 36, b"PRESS ANY KEY WHEN", p.text, color, F6);
            text_center(api, W / 2, 50, b"THE SCREEN GOES GREEN", p.text, color, F6);
            text_center(api, W / 2, H - 11, b"MENU START", p.dim, color, F6);
        }
        Phase::Ready => {
            let done = s.n == TRIES;
            let sum: u32 = s.times[..s.n].iter().sum();
            let ms = if done { sum / TRIES as u32 } else { s.times[s.n - 1] };
            text(api, 8, 20, if done { b"AVERAGE" } else { b"THIS TIME" }, p.dim, color, F6);
            let x = text(api, 8, 32, Num::new(api, ms).as_bytes(), p.accent, color, F9);
            text(api, x + 6, 38, b"MS", p.dim, color, F6);
            for (i, &ms) in s.times[..s.n].iter().enumerate() {
                let y = 56 + i as i16 * 11;
                text(api, 8, y, Num::new(api, i as u32 + 1).as_bytes(), p.dim, color, F6);
                text_right(api, 44, y, Num::new(api, ms).as_bytes(), p.text, color, F6);
                // Half a second is the full width.
                (api.fill_rect)(52, y + 1, (ms.min(500) / 5) as u16 + 1, 7, if ms == s.best { p.ok } else { p.accent });
            }
            text_center(api, W / 2, H - 11, if done { b"MENU AGAIN" } else { b"MENU NEXT " }, p.dim, color, F6);
        }
    }
    let best = Line::new();
    title(api, b"REACTION", if s.best == 0 { best } else { best.s(b"BEST ").n(api, s.best) }.as_bytes());
}
