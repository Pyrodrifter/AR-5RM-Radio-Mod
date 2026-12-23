//! HAM QUIZ: practice questions on what a new ham in the USA has to know. The questions are
//! this app's own, not the exam's.

use app_theme::{row, title};
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

/// A line each: the question, the right answer and two wrong ones, with bars between.
/// Questions fit in four lines of 25 letters, and answers in 22.
pub static QUESTIONS: &[u8] = include_bytes!("questions.txt");
const COUNT: usize = {
    let (mut n, mut i) = (0, 0);
    while i < QUESTIONS.len() {
        n += (QUESTIONS[i] == 10) as usize;
        i += 1;
    }
    n
};
const WIDE: usize = 25;
const TEXT_Y: i16 = 17;
const ANSWER_Y: i16 = 63;
const ANSWER_H: i16 = 17;

struct State {
    order: [u8; COUNT],
    at: usize,
    /// Which answer is on each row; answer 0 is the right one.
    rows: [u8; 3],
    chosen: Option<u8>,
    right: u32,
    done: bool,
    rng: Rng,
    dirty: bool,
}

static mut STATE: State = State {
    order: [0; COUNT],
    at: 0,
    rows: [0, 1, 2],
    chosen: None,
    right: 0,
    done: false,
    rng: Rng::new(),
    dirty: true,
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => start(api, s),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS } => match (id, s.chosen) {
            (1..=3, None) if !s.done => {
                s.chosen = Some(id - 1);
                s.right += u32::from(s.rows[id as usize - 1] == 0);
                s.dirty = true;
            }
            (KEY_MENU | KEY_DOWN | 5, _) if s.done => start(api, s),
            (KEY_MENU | KEY_DOWN | 5, Some(_)) => {
                s.at += 1;
                s.done = s.at == COUNT;
                deal(s);
            }
            _ => {}
        },
        AppEvent::Draw if s.dirty => {
            s.dirty = false;
            draw(api, s);
        }
        _ => {}
    }
    AppResult::Continue
}

fn start(api: &Api, s: &mut State) {
    s.rng.seed(api);
    for i in 0..COUNT {
        // Each one swaps places with one already dealt.
        let j = s.rng.below(i as u32 + 1) as usize;
        s.order[i] = s.order[j];
        s.order[j] = i as u8;
    }
    s.at = 0;
    s.right = 0;
    s.done = false;
    deal(s);
}

fn deal(s: &mut State) {
    s.chosen = None;
    s.rows = [0, 1, 2];
    for i in 0..3 {
        let j = s.rng.below(3) as usize;
        s.rows.swap(i, j);
    }
    s.dirty = true;
}

fn draw(api: &Api, s: &State) {
    let p = pal();
    (api.fill_rect)(0, 14, W as u16, H as u16 - 14, p.bg);
    let asked = s.at as u32 + u32::from(s.chosen.is_some());
    let score = Line::new().n(api, s.right).s(b"/").n(api, asked);
    title(api, b"HAM QUIZ", score.as_bytes());
    if s.done {
        let score = Line::new().n(api, s.right * 100 / COUNT as u32).s(b"% RIGHT");
        text_center(api, W / 2, 44, score.as_bytes(), p.accent, p.bg, F9);
        // The exam asks for 26 right of 35.
        let word: &[u8] = if s.right * 35 >= COUNT as u32 * 26 { b"THAT WOULD PASS" } else { b"A PASS NEEDS 74%" };
        text_center(api, W / 2, 70, word, p.text, p.bg, F6);
        text(api, 8, H - 11, b"MENU START AGAIN", p.dim, p.bg, F6);
        return;
    }
    let line = QUESTIONS.split(|&c| c == 10).nth(s.order[s.at] as usize).unwrap_or(b"");
    let mut parts = line.split(|&c| c == b'|');
    let mut rest = parts.next().unwrap_or(b"");
    let mut y = TEXT_Y;
    while !rest.is_empty() {
        // Whole words on each line.
        let mut end = rest.len();
        if end > WIDE {
            end = rest[..=WIDE].iter().rposition(|&c| c == b' ').unwrap_or(WIDE);
        }
        text(api, 5, y, &rest[..end], p.text, p.bg, F6);
        rest = rest[end..].strip_prefix(b" ").unwrap_or(&rest[end..]);
        y += 11;
    }
    for (i, &answer) in s.rows.iter().enumerate() {
        let y = ANSWER_Y + i as i16 * ANSWER_H;
        let bg = row(api, y, ANSWER_H as u16 - 1, s.chosen == Some(i as u8));
        let color = match (s.chosen, answer) {
            (None, _) => p.text,
            (_, 0) => p.ok,
            (Some(c), _) if c as usize == i => p.alert,
            _ => p.dim,
        };
        text(api, 8, y + 3, &b"123"[i..=i], p.accent, bg, F6);
        text(api, 20, y + 3, parts.clone().nth(answer as usize).unwrap_or(b""), color, bg, F6);
    }
    let hint: &[u8] = match s.chosen {
        None => b"1 2 3 ANSWER",
        Some(c) if s.rows[c as usize] == 0 => b"RIGHT!  MENU NEXT",
        Some(_) => b"NOT QUITE  MENU NEXT",
    };
    text(api, 8, H - 11, hint, p.dim, p.bg, F6);
}
