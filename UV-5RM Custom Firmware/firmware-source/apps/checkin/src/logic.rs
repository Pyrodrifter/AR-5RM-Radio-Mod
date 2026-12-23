//! CHECK IN: how long ago did each of nine teams call? Press a team's number when it calls.
//! It counts only while the app is open, so EXIT asks again when teams are out.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const TEAMS: usize = 9;
const ROW: i16 = 12;
const TOP: i16 = 17;
/// Minutes a team may be silent.
static LIMITS: [u32; 5] = [30, 60, 5, 10, 15];

struct State {
    /// When each team called, and which are out: one bit for each.
    last: [u32; TEAMS],
    out: u16,
    limit: usize,
    /// What the last key changed: the team, its time before, and which were out.
    before: Option<(usize, u32, u16)>,
    /// The second on the screen.
    shown: u32,
    asked: bool,
    full: bool,
}

const EMPTY: State = State { last: [0; TEAMS], out: 0, limit: 0, before: None, shown: 0, asked: false, full: true };
static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    let now = (api.uptime_100us)();
    match ev {
        AppEvent::Enter => *s = EMPTY,
        AppEvent::Leave => (api.set_backlight_hold)(false),
        AppEvent::Key { id, kind: kind @ (SINGLE | LONG) } => {
            let asked = core::mem::replace(&mut s.asked, false);
            s.full = true;
            match id {
                KEY_EXIT if s.out == 0 || asked => return AppResult::Exit,
                KEY_EXIT => s.asked = true,
                1..=9 => {
                    let i = id as usize - 1;
                    s.before = Some((i, s.last[i], s.out));
                    if kind == LONG {
                        s.out &= !(1 << i);
                    } else {
                        s.last[i] = now;
                        s.out |= 1 << i;
                    }
                }
                KEY_STAR => {
                    if let Some((i, last, out)) = s.before.take() {
                        s.last[i] = last;
                        s.out = out;
                    }
                }
                KEY_MENU => s.limit = (s.limit + 1) % LIMITS.len(),
                _ => {}
            }
        }
        AppEvent::Draw => draw(api, s, now),
        _ => {}
    }
    AppResult::Continue
}

/// 5:07 or 1:05:07
fn time(api: &Api, secs: u32) -> Line {
    let two = |line: Line, v: u32| if v < 10 { line.s(b"0") } else { line }.n(api, v);
    let (h, m) = (secs / 3600, secs / 60 % 60);
    let line = if h > 0 { two(Line::new().n(api, h).s(b":"), m) } else { Line::new().n(api, m) };
    two(line.s(b":"), secs % 60)
}

fn draw(api: &Api, s: &mut State, now: u32) {
    let p = pal();
    let limit = LIMITS[s.limit] * 60;
    let full = core::mem::replace(&mut s.full, false);
    if full {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"CHECK IN", Line::new().n(api, limit / 60).s(b" MIN").as_bytes());
        if s.out == 0 {
            for (i, line) in [b"PRESS A TEAM'S NUMBER" as &[u8], b"EACH TIME IT CALLS IN", b"", b"HOLD IT: TEAM IS BACK",
                b"MENU: TIME LIMIT", b"*: UNDO THE LAST KEY"].into_iter().enumerate() {
                text(api, 16, 26 + i as i16 * 13, line, if i < 2 { p.text } else { p.dim }, p.bg, F6);
            }
            (api.set_backlight_hold)(false);
        }
    }
    if s.out == 0 || !full && s.shown == now / 10_000 {
        return;
    }
    s.shown = now / 10_000;
    let mut late = false;
    for i in 0..TEAMS {
        let y = TOP + i as i16 * ROW;
        let out = s.out >> i & 1 != 0;
        if full {
            text(api, 6, y, Num::new(api, i as u32 + 1).as_bytes(), if out { p.text } else { p.line }, p.bg, F6);
        }
        if !out {
            continue;
        }
        let secs = now.wrapping_sub(s.last[i]) / 10_000;
        late |= secs >= limit;
        let color = if secs >= limit { p.alert } else if secs >= limit * 3 / 4 { p.warn } else { p.ok };
        let w = (secs * 88 / limit).min(88) as u16;
        // Too late blinks.
        let lit = secs < limit || s.shown % 2 == 0;
        (api.fill_rect)(18, y + 1, w, 7, if lit { color } else { p.card });
        (api.fill_rect)(18 + w as i16, y + 1, 88 - w, 7, p.card);
        (api.fill_rect)(108, y, 50, 10, p.bg);
        text_right(api, 156, y, time(api, secs).as_bytes(), if secs >= limit { color } else { p.text }, p.bg, F6);
    }
    // Somebody has to see it.
    (api.set_backlight_hold)(late);
    if s.asked {
        panel(api, &[(b"TEAMS ARE STILL OUT", p.warn), (b"EXIT AGAIN TO CLOSE", p.text), (b"1-9 GOES ON", p.dim)]);
    }
}
