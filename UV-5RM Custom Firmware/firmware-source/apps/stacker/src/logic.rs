//! STACKER: drop each floor on the one below. What hangs over is cut off.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const STEP: u32 = 160;
const F: i16 = 16;
const TOP: i16 = 15;
const TALL: i16 = 8;
/// Floors on the screen under the moving one.
const SEEN: usize = 11;
const FIRST: i16 = 64;

/// Left side and width.
type Floor = (i16, i16);

struct State {
    floors: [Floor; SEEN],
    count: usize,
    x: i16,
    speed: i16,
    wide: i16,
    score: u32,
    best: u32,
    /// Exact drops in a row.
    row: u32,
    over: bool,
    was: i16,
    time: u32,
    full: bool,
}

static mut STATE: State = State {
    floors: [(0, 0); SEEN], count: 0, x: 0, speed: 0, wide: 0, score: 0, best: 0, row: 0, over: false, was: 0, time: 0, full: true,
};

/// For the tests: the moving floor, the one under it, the score, and if it's over.
#[allow(dead_code)]
pub fn now() -> (Floor, Floor, u32, bool) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    ((s.x / F, s.wide), s.floors[s.count - 1], s.score, s.over)
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.best = 0;
            fresh(s);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: 5 | KEY_MENU | KEY_DOWN, kind: PRESS } => {
            if s.over { fresh(s) } else { drop(s) }
            s.full = true;
        }
        AppEvent::Tick { dt_100us } if !s.over => {
            s.time = (s.time + dt_100us).min(STEP * 4);
            while s.time >= STEP {
                s.time -= STEP;
                s.x += s.speed;
                let end = (W - s.wide) * F;
                if s.x <= 0 || s.x >= end {
                    s.x = s.x.clamp(0, end);
                    s.speed = -s.speed;
                }
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn fresh(s: &mut State) {
    s.floors[0] = ((W - FIRST) / 2, FIRST);
    (s.count, s.x, s.speed, s.wide) = (1, 0, 20, FIRST);
    (s.score, s.row, s.over, s.time, s.full) = (0, 0, false, 0, true);
}

fn drop(s: &mut State) {
    let under = s.floors[s.count - 1];
    let mut x = s.x / F;
    // Nearly right is right.
    if x.abs_diff(under.0) <= 2 {
        x = under.0;
        s.row += 1;
        // Three in a row win some width back.
        if s.row % 3 == 0 && s.wide < FIRST {
            s.wide = (s.wide + 6).min(FIRST).min(W - x);
        }
    } else {
        s.row = 0;
        let (a, b) = (x.max(under.0), (x + s.wide).min(under.0 + under.1));
        if b <= a {
            s.over = true;
            return;
        }
        (x, s.wide) = (a, b - a);
    }
    if s.count == SEEN {
        for i in 1..SEEN {
            s.floors[i - 1] = s.floors[i];
        }
        s.count -= 1;
    }
    s.floors[s.count] = (x, s.wide);
    s.count += 1;
    s.score += 1;
    s.best = s.best.max(s.score);
    // In from one side, then the other, and faster.
    let speed = 20 + s.score.min(40) as i16;
    let left = s.score % 2 == 0;
    (s.x, s.speed) = if left { (0, speed) } else { ((W - s.wide) * F, -speed) };
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let y = H - (s.count as i16 + 1) * TALL;
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        let line = Line::new().n(api, s.score).s(b"  BEST ").n(api, s.best);
        title(api, b"STACKER", b"");
        text_right(api, 156, 2, line.as_bytes(), p.dim, p.bg, F6);
        let colors = [p.accent, p.warn, p.alert, p.ok];
        for (i, &(x, w)) in s.floors[..s.count].iter().enumerate() {
            let floor = s.score as usize + i + 1 - s.count;
            (api.fill_rect)(x, H - (i as i16 + 1) * TALL, w as u16, TALL as u16 - 1, colors[floor / 4 % 4]);
        }
        if s.over {
            let line = Line::new().s(b"FLOORS ").n(api, s.score);
            panel(api, &[(line.as_bytes(), p.text), (b"5 AGAIN", p.dim)]);
        } else if s.score == 0 {
            text_center(api, W / 2, TOP + 12, b"5 DROPS THE FLOOR", p.dim, p.bg, F6);
        }
        s.was = s.x / F;
        (api.fill_rect)(s.was, y, s.wide as u16, TALL as u16 - 1, if s.over { p.dim } else { p.text });
        return;
    }
    let x = s.x / F;
    if s.over || x == s.was {
        return;
    }
    // Only the ends.
    let by = (x - s.was).abs().min(s.wide);
    let gone = if x > s.was { s.was } else { s.was + s.wide - by };
    (api.fill_rect)(gone, y, by as u16, TALL as u16 - 1, p.bg);
    (api.fill_rect)(x, y, s.wide as u16, TALL as u16 - 1, p.text);
    s.was = x;
}
