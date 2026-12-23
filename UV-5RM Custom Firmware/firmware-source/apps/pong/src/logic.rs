//! PONG: against the radio, first to seven.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const STEP: u32 = 160;
/// Places are in sixteenths of a dot.
const F: i16 = 16;
const TOP: i16 = 15;
const BALL: i16 = 4;
const TALL: i16 = 24;
const YOU_X: i16 = 6;
const IT_X: i16 = W - 9;
const TO_WIN: u32 = 7;

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Ready,
    Play,
    Over,
}

struct State {
    phase: Phase,
    ball: (i16, i16),
    speed: (i16, i16),
    /// Yours and the radio's paddle, the top of each.
    pads: [i16; 2],
    /// Where the radio thinks it should be: it misjudges a little.
    aim: i16,
    score: [u32; 2],
    /// What's on the screen now.
    drawn: ((i16, i16), [i16; 2]),
    held: Held,
    time: u32,
    rng: Rng,
    full: bool,
}

static mut STATE: State = State {
    phase: Phase::Ready, ball: (0, 0), speed: (0, 0), pads: [0; 2], aim: 0, score: [0; 2], drawn: ((0, 0), [0; 2]),
    held: Held::new(), time: 0, rng: Rng::new(), full: true,
};

/// For the tests: the ball's middle, your paddle's middle, the scores, and if it's over.
#[allow(dead_code)]
pub fn now() -> (i16, i16, i16, [u32; 2], bool) {
    let s = unsafe { &*core::ptr::addr_of!(STATE) };
    (s.ball.0 / F + BALL / 2, s.ball.1 / F + BALL / 2, s.pads[0] / F + TALL / 2, s.score, s.phase == Phase::Over)
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            s.rng.seed(api);
            fresh(s);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind } => {
            s.held.update(id, kind);
            if kind == PRESS {
                if s.phase == Phase::Over && id == KEY_MENU {
                    fresh(s);
                } else if s.phase == Phase::Ready {
                    (s.phase, s.full) = (Phase::Play, true);
                }
            }
        }
        AppEvent::Tick { dt_100us } if s.phase == Phase::Play => {
            s.time = (s.time + dt_100us).min(STEP * 4);
            while s.time >= STEP && s.phase == Phase::Play {
                s.time -= STEP;
                step(s);
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn fresh(s: &mut State) {
    (s.score, s.time) = ([0; 2], 0);
    s.pads = [(71 - TALL / 2) * F; 2];
    s.phase = Phase::Ready;
    s.held.clear();
    s.full = true;
    serve(s, false);
}

fn serve(s: &mut State, to_you: bool) {
    s.ball = ((W - BALL) / 2 * F, 69 * F);
    let up = s.rng.below(33) as i16 - 16;
    s.speed = (if to_you { -26 } else { 26 }, up);
    think(s);
}

/// The radio aims for where the ball is going to be, and is off by up to 15 dots.
fn think(s: &mut State) {
    s.aim = (s.rng.below(31) as i16 - 15) * F;
}

fn step(s: &mut State) {
    let low = (H - TALL) * F;
    let up = s.held.has(2) || s.held.has(KEY_UP);
    let down = s.held.has(8) || s.held.has(KEY_DOWN);
    s.pads[0] = (s.pads[0] + (down as i16 - up as i16) * 38).clamp(TOP * F, low);
    if s.speed.0 > 0 {
        let want = s.ball.1 + (BALL - TALL) / 2 * F + s.aim;
        s.pads[1] = (s.pads[1] + (want - s.pads[1]).clamp(-24, 24)).clamp(TOP * F, low);
    }
    s.ball.0 += s.speed.0;
    s.ball.1 += s.speed.1;
    let floor = (H - BALL) * F;
    if s.ball.1 < TOP * F || s.ball.1 > floor {
        s.ball.1 = s.ball.1.clamp(TOP * F, floor);
        s.speed.1 = -s.speed.1;
    }
    let mine = s.speed.0 < 0;
    let pad = s.pads[!mine as usize];
    let line = if mine { (YOU_X + 3) * F } else { (IT_X - BALL) * F };
    let past = if mine { s.ball.0 <= line } else { s.ball.0 >= line };
    // Only while it crosses the front of the paddle, not once it's behind.
    let front = (s.ball.0 - line).abs() <= s.speed.0.abs();
    if past && front && s.ball.1 + BALL * F > pad && s.ball.1 < pad + TALL * F {
        s.ball.0 = line;
        let faster = (s.speed.0.abs() + 2).min(56);
        s.speed.0 = if mine { faster } else { -faster };
        // The edges of the paddle send it away steeper.
        s.speed.1 = (s.ball.1 + BALL / 2 * F - pad - TALL / 2 * F) / 6 + s.rng.below(5) as i16 - 2;
        think(s);
    } else if s.ball.0 < 0 || s.ball.0 > (W - BALL) * F {
        let winner = mine as usize;
        s.score[winner] += 1;
        s.full = true;
        if s.score[winner] == TO_WIN {
            s.phase = Phase::Over;
        }
        serve(s, !mine);
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"PONG", Line::new().n(api, s.score[0]).s(b" - ").n(api, s.score[1]).as_bytes());
        s.drawn = (s.ball, s.pads);
        for i in 0..2 {
            pad(api, i, s.pads[i] / F, TALL, if i == 0 { p.accent } else { p.text });
        }
        match s.phase {
            Phase::Ready => panel(api, &[(b"FIRST TO SEVEN", p.text), (b"ARROWS OR 2 AND 8", p.dim), (b"ANY KEY STARTS", p.dim)]),
            Phase::Over if s.score[0] == TO_WIN => panel(api, &[(b"YOU WIN", p.ok), (b"MENU AGAIN", p.dim)]),
            Phase::Over => panel(api, &[(b"THE RADIO WINS", p.warn), (b"MENU AGAIN", p.dim)]),
            Phase::Play => {}
        }
    }
    if s.phase != Phase::Play {
        return;
    }
    let ball = |at: (i16, i16), color| (api.fill_rect)(at.0 / F, at.1 / F, BALL as u16, BALL as u16, color);
    ball(s.drawn.0, p.bg);
    for y in (18..H - 4).step_by(10) {
        (api.fill_rect)(W / 2 - 1, y, 2, 5, p.card_hi);
    }
    for i in 0..2 {
        // Only the ends that change, so it doesn't flicker.
        let (was, now) = (s.drawn.1[i] / F, s.pads[i] / F);
        let color = if i == 0 { p.accent } else { p.text };
        if now > was {
            pad(api, i, was, now - was, p.bg);
        } else if now < was {
            pad(api, i, now + TALL, was - now, p.bg);
        }
        pad(api, i, now, TALL, color);
    }
    ball(s.ball, p.text);
    s.drawn = (s.ball, s.pads);
}

fn pad(api: &Api, i: usize, y: i16, h: i16, color: u16) {
    let end = (y + h).min(H);
    if end > y {
        (api.fill_rect)(if i == 0 { YOU_X } else { IT_X }, y, 3, (end - y) as u16, color);
    }
}
