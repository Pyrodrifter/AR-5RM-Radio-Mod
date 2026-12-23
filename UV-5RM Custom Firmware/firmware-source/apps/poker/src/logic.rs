//! VIDEO POKER: five cards, keep some, change the rest. A pair of jacks or better pays.
//! The points are only points.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/clip.rs"]
mod clip;

/// The hands from nothing up, and what each pays for one point.
static HANDS: [(&[u8], u32); 10] = [
    (b"NOTHING", 0), (b"JACKS OR BETTER", 1), (b"TWO PAIRS", 2), (b"THREE ALIKE", 3), (b"STRAIGHT", 4), (b"FLUSH", 6), (b"FULL HOUSE", 9),
    (b"FOUR ALIKE", 25), (b"STRAIGHT FLUSH", 50), (b"ROYAL FLUSH", 250),
];

/// Cards are 0 to 51: thirteen of each suit, from the two to the ace.
pub fn hand(cards: &[u8; 5]) -> usize {
    let mut n = [0u8; 13];
    let mut suits = [0u8; 4];
    let mut seen = 0u32;
    for &c in cards {
        n[c as usize % 13] += 1;
        suits[c as usize / 13] += 1;
        seen |= 1 << (c % 13);
    }
    let flush = suits.contains(&5);
    // Five that follow each other, or the ace under the two.
    let straight = (0..9).any(|i| seen == 31 << i) || seen == 0x100F;
    let pairs = n.iter().filter(|&&v| v == 2).count();
    let three = n.contains(&3);
    if flush && straight {
        if seen == 31 << 8 { 9 } else { 8 }
    } else if n.contains(&4) {
        7
    } else if three && pairs == 1 {
        6
    } else if flush {
        5
    } else if straight {
        4
    } else if three {
        3
    } else if pairs == 2 {
        2
    } else {
        n[9..].contains(&2) as usize
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// Choose what to bet. The last hand is still there.
    Bet,
    Keep,
}

struct State {
    phase: Phase,
    deck: [u8; 52],
    used: usize,
    cards: [u8; 5],
    keep: [bool; 5],
    points: u32,
    bet: u32,
    /// What the last hand was and paid. 255: there was none.
    was: u8,
    won: u32,
    rng: Rng,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State {
    phase: Phase::Bet, deck: [0; 52], used: 0, cards: [0; 5], keep: [false; 5], points: 100, bet: 1, was: 255, won: 0, rng: Rng::new(),
    full: true, dirty: true,
};

/// For the tests: the cards, the points, the bet, if it asks what to keep, and the last hand.
#[allow(dead_code)]
pub fn now() -> (&'static mut [u8; 5], u32, u32, bool, u8, u32) {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    (&mut s.cards, s.points, s.bet, s.phase == Phase::Keep, s.was, s.won)
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            for (i, c) in s.deck.iter_mut().enumerate() {
                *c = i as u8;
            }
            (s.phase, s.points, s.bet, s.was, s.won, s.full) = (Phase::Bet, 100, 1, 255, 0, true);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS } => {
            s.dirty = true;
            match (s.phase, id) {
                (Phase::Bet, KEY_UP) => s.bet = (s.bet % 5 + 1).min(s.points.max(1)),
                (Phase::Bet, KEY_DOWN) => s.bet = if s.bet > 1 { s.bet - 1 } else { s.points.clamp(1, 5) },
                (Phase::Bet, 0 | KEY_MENU) => {
                    if s.points == 0 {
                        (s.points, s.bet) = (100, 1);
                    }
                    s.rng.seed(api);
                    for i in (1..52).rev() {
                        s.deck.swap(i, s.rng.below(i as u32 + 1) as usize);
                    }
                    s.cards.copy_from_slice(&s.deck[..5]);
                    s.used = 5;
                    s.bet = s.bet.min(s.points);
                    s.points -= s.bet;
                    (s.phase, s.keep) = (Phase::Keep, [false; 5]);
                }
                (Phase::Keep, 1..=5) => s.keep[id as usize - 1] ^= true,
                (Phase::Keep, 0 | KEY_MENU) => {
                    for i in 0..5 {
                        if !s.keep[i] {
                            s.cards[i] = s.deck[s.used];
                            s.used += 1;
                        }
                    }
                    let h = hand(&s.cards);
                    // The highest hand pays more for the full bet.
                    s.won = if h == 9 && s.bet == 5 { 4000 } else { HANDS[h].1 * s.bet };
                    s.points += s.won;
                    (s.was, s.phase) = (h as u8, Phase::Bet);
                }
                _ => {}
            }
        }
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

/// Clubs, diamonds, hearts, spades.
static SUITS: [[u16; 9]; 4] = [
    [0x1C00, 0x3E00, 0x3E00, 0x7F00, 0xFF80, 0xFF80, 0x6B00, 0x0800, 0x1C00],
    [0x0800, 0x1C00, 0x3E00, 0x7F00, 0xFF80, 0x7F00, 0x3E00, 0x1C00, 0x0800],
    [0x6300, 0xF780, 0xFF80, 0xFF80, 0xFF80, 0x7F00, 0x3E00, 0x1C00, 0x0800],
    [0x0800, 0x1C00, 0x3E00, 0x7F00, 0xFF80, 0xFF80, 0x6B00, 0x0800, 0x1C00],
];

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    title(api, b"VIDEO POKER", Num::new(api, s.points).as_bytes());
    let have = if s.phase == Phase::Keep { hand(&s.cards) } else if s.was < 10 { s.was as usize } else { 0 };
    // What pays, the best first.
    for i in 1..10 {
        let k = 9 - i as i16;
        let (x, y) = (if k < 5 { 3 } else { 84 }, 16 + k % 5 * 9);
        let on = i == have;
        (api.fill_rect)(x, y, 74, 9, if on { p.accent } else { p.bg });
        let bg = if on { p.accent } else { p.bg };
        let short: &[u8] = match i { 1 => b"JACKS +", 8 => b"STR FLUSH", _ => HANDS[i].0 };
        text(api, x + 2, y + 1, short, if on { p.bg } else { p.dim }, bg, F5);
        text_right(api, x + 73, y + 1, Num::new(api, HANDS[i].1).as_bytes(), if on { p.bg } else { p.text }, bg, F5);
    }
    let shown = s.phase == Phase::Keep || s.was < 10;
    for i in 0..5 {
        let x = 4 + i as i16 * 31;
        let y = 65;
        (api.fill_rect)(x, y, 28, 36, if shown { 0xFFFF } else { p.card_hi });
        if shown {
            let c = s.cards[i];
            let ink = if matches!(c / 13, 1 | 2) { 0xD000 } else { 0x0000 };
            let name: &[u8] = [b"2" as &[u8], b"3", b"4", b"5", b"6", b"7", b"8", b"9", b"10", b"J", b"Q", b"K", b"A"][c as usize % 13];
            text(api, x + 3, y + 1, name, ink, 0xFFFF, F9);
            clip::sprite(api, 0, x + 15, y + 23, &SUITS[c as usize / 13], ink);
        }
        (api.fill_rect)(x, 102, 28, 10, p.bg);
        if s.phase == Phase::Keep {
            let keep = s.keep[i];
            let key = Num::new(api, i as u32 + 1);
            text_center(api, x + 14, 103, if keep { b"KEEP" } else { key.as_bytes() }, if keep { p.ok } else { p.dim }, p.bg, F6);
        }
    }
    (api.fill_rect)(0, 114, W as u16, 14, p.bg);
    if s.phase == Phase::Keep {
        text(api, 4, 116, b"1-5 KEEP    0 CHANGE REST", p.dim, p.bg, F6);
        return;
    }
    let line = Line::new().s(b"BET ").n(api, s.bet).s(b"  0 DEALS");
    text(api, 4, 116, line.as_bytes(), p.text, p.bg, F6);
    if s.points == 0 {
        text_right(api, 156, 116, b"ALL GONE", p.alert, p.bg, F6);
    } else if s.was < 10 {
        let line = Line::new().s(b"WON ").n(api, s.won);
        text_right(api, 156, 116, line.as_bytes(), if s.won > 0 { p.ok } else { p.dim }, p.bg, F6);
    }
}
