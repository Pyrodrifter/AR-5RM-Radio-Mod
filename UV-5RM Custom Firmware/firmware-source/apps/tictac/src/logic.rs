//! TIC TAC TOE against the radio. The squares are where 1 to 9 are on the keypad.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const X: i16 = 8;
const Y: i16 = 16;
const CELL: i16 = 33;
const ALL: u16 = 0o777;
static LINES: [u16; 8] = [0o007, 0o070, 0o700, 0o111, 0o222, 0o444, 0o421, 0o124];

pub fn won(squares: u16) -> bool {
    LINES.iter().any(|&l| squares & l == l)
}

/// How good it is for `me`, whose turn it is. A win soon is better than one later.
fn score(me: u16, them: u16, mut low: i8, high: i8) -> i8 {
    if won(them) {
        return (me | them).count_ones() as i8 - 10;
    }
    if me | them == ALL {
        return 0;
    }
    for i in 0..9 {
        let square = 1 << i;
        if (me | them) & square == 0 {
            let v = -score(them, me | square, -high, -low);
            if v >= high {
                return v;
            }
            low = low.max(v);
        }
    }
    low
}

/// The best square for `me`. Looks at them from `first` on, so equal ones take turns.
pub fn best(me: u16, them: u16, first: usize) -> usize {
    let (mut found, mut high) = (0, -20);
    for k in 0..9 {
        let i = (first + k) % 9;
        if (me | them) >> i & 1 == 0 {
            let v = -score(them, me | 1 << i, -20, -high);
            if v > high {
                (found, high) = (i, v);
            }
        }
    }
    found
}

#[derive(Clone, Copy, PartialEq)]
enum End {
    No,
    You,
    Radio,
    Drawn,
}

struct State {
    you: u16,
    radio: u16,
    /// Until the radio's move; 0 is your turn.
    wait: u32,
    end: End,
    radio_first: bool,
    hard: bool,
    tally: [u32; 3],
    rng: Rng,
    dirty: bool,
}

static mut STATE: State = State {
    you: 0,
    radio: 0,
    wait: 0,
    end: End::No,
    radio_first: false,
    hard: false,
    tally: [0; 3],
    rng: Rng::new(),
    dirty: true,
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => start(s, false, false),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS } => match id {
            // The other level counts from 0.
            KEY_STAR => start(s, !s.hard, false),
            KEY_MENU if s.end != End::No => {
                let tally = s.tally;
                start(s, s.hard, !s.radio_first);
                s.tally = tally;
            }
            1..=9 if s.end == End::No && s.wait == 0 => {
                let square = 1 << (id - 1);
                if (s.you | s.radio) & square == 0 {
                    s.rng.seed(api);
                    s.you |= square;
                    s.wait = 3_000;
                    look(s);
                }
            }
            _ => {}
        },
        AppEvent::Tick { dt_100us } if s.wait > 0 => {
            s.wait = s.wait.saturating_sub(dt_100us);
            if s.wait == 0 {
                let mut i = s.rng.below(9) as usize;
                if s.hard || s.rng.below(2) == 0 {
                    i = best(s.radio, s.you, i);
                } else {
                    while (s.you | s.radio) >> i & 1 != 0 {
                        i = (i + 1) % 9;
                    }
                }
                s.radio |= 1 << i;
                look(s);
            }
        }
        AppEvent::Draw if s.dirty => {
            s.dirty = false;
            draw(api, s);
        }
        _ => {}
    }
    AppResult::Continue
}

fn start(s: &mut State, hard: bool, radio_first: bool) {
    (s.you, s.radio, s.end) = (0, 0, End::No);
    (s.hard, s.radio_first, s.tally) = (hard, radio_first, [0; 3]);
    s.wait = if radio_first { 3_000 } else { 0 };
    s.dirty = true;
}

/// Is it over?
fn look(s: &mut State) {
    s.dirty = true;
    s.end = if won(s.you) {
        End::You
    } else if won(s.radio) {
        End::Radio
    } else if s.you | s.radio == ALL {
        End::Drawn
    } else {
        return;
    };
    s.wait = 0;
    s.tally[s.end as usize - 1] += 1;
}

fn draw(api: &Api, s: &State) {
    let p = pal();
    (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
    title(api, b"TIC TAC TOE", if s.hard { b"HARD" } else { b"EASY" });
    let line = LINES.iter().find(|&&l| s.you & l == l || s.radio & l == l).copied().unwrap_or(0);
    for i in 0..9 {
        let (x, y) = (X + i % 3 * CELL, Y + i / 3 * CELL);
        let bg = if line >> i & 1 != 0 { p.card_hi } else { p.card };
        (api.fill_rect)(x, y, CELL as u16 - 2, CELL as u16 - 2, bg);
        if s.you >> i & 1 != 0 {
            for k in 0..19 {
                (api.fill_rect)(x + 5 + k, y + 5 + k, 3, 3, p.accent);
                (api.fill_rect)(x + 23 - k, y + 5 + k, 3, 3, p.accent);
            }
        } else if s.radio >> i & 1 != 0 {
            (api.draw_circle)(x + 15, y + 15, 11, p.text, true);
            (api.draw_circle)(x + 15, y + 15, 8, bg, true);
        } else {
            text(api, x + 13, y + 11, &[b'1' + i as u8], p.dim, bg, F6);
        }
    }
    for (i, name) in [&b"YOU "[..], b"RADIO ", b"DRAWN "].iter().enumerate() {
        text(api, 110, 24 + i as i16 * 14, Line::new().s(name).n(api, s.tally[i]).as_bytes(), if s.end as usize == i + 1 { p.accent } else { p.dim }, p.bg, F5);
    }
    let say: &[u8] = match s.end {
        End::No if s.wait > 0 => b"",
        End::No => b"1-9 PLAY  * LEVEL",
        End::You => b"YOU WIN!  MENU AGAIN",
        End::Radio => b"RADIO WINS  MENU AGAIN",
        End::Drawn => b"A DRAW  MENU AGAIN",
    };
    text_center(api, W / 2, H - 11, say, if s.end == End::No { p.dim } else { p.text }, p.bg, F6);
}
