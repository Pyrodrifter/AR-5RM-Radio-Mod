//! BLACKJACK for play chips: get nearer to 21 than the dealer, who draws to 17.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const CARD_W: i16 = 21;
const CARD_H: i16 = 29;
const PURSE: u32 = 100;
const MOST: usize = 12;
/// Between the dealer's cards.
const PACE: u32 = 4_500;
/// Spades, hearts, clubs, diamonds: 7 by 7.
static SUITS: [[u8; 7]; 4] = [
    [0x08, 0x1C, 0x3E, 0x7F, 0x7F, 0x2A, 0x1C],
    [0x36, 0x7F, 0x7F, 0x7F, 0x3E, 0x1C, 0x08],
    [0x1C, 0x1C, 0x6B, 0x7F, 0x6B, 0x08, 0x1C],
    [0x08, 0x1C, 0x3E, 0x7F, 0x3E, 0x1C, 0x08],
];

#[derive(Clone, Copy)]
struct Hand {
    cards: [u8; MOST],
    n: usize,
}

impl Hand {
    const NONE: Hand = Hand { cards: [0; MOST], n: 0 };

    fn cards(&self) -> &[u8] {
        &self.cards[..self.n]
    }

    fn sum(&self) -> u32 {
        total(self.cards()).0
    }

    fn jack(&self) -> bool {
        self.n == 2 && self.sum() == 21
    }
}

/// What the cards count, and whether an ace in it counts 11.
pub fn total(cards: &[u8]) -> (u32, bool) {
    let (mut sum, mut ace) = (0, false);
    for c in cards {
        sum += (c % 13 + 1).min(10) as u32;
        ace |= c % 13 == 0;
    }
    if ace && sum <= 11 {
        (sum + 10, true)
    } else {
        (sum, false)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Bet,
    You,
    Dealer,
    Over,
}

struct State {
    deck: [u8; 52],
    /// Cards dealt from it.
    used: usize,
    you: Hand,
    dealer: Hand,
    chips: u32,
    bet: u32,
    /// The bet, or twice that.
    stake: u32,
    phase: Phase,
    time: u32,
    say: &'static [u8],
    rng: Rng,
    dirty: bool,
}

static mut STATE: State = State {
    deck: [0; 52],
    used: 52,
    you: Hand::NONE,
    dealer: Hand::NONE,
    chips: PURSE,
    bet: 10,
    stake: 0,
    phase: Phase::Bet,
    time: 0,
    say: b"",
    rng: Rng::new(),
    dirty: true,
};

fn state() -> &'static mut State {
    unsafe { &mut *core::ptr::addr_of_mut!(STATE) }
}

/// For the tests: your cards, the dealer's, and whether the hand is over, and your chips.
#[allow(dead_code)]
pub fn table() -> (&'static [u8], &'static [u8], bool, u32) {
    let s = state();
    (s.you.cards(), s.dealer.cards(), s.phase == Phase::Over, s.chips)
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = state();
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            (s.chips, s.bet, s.used, s.phase) = (PURSE, 10, 52, Phase::Bet);
            (s.you, s.dealer) = (Hand::NONE, Hand::NONE);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS } => match (s.phase, id) {
            (Phase::Over, KEY_MENU) if s.chips < 10 => {
                (s.chips, s.phase) = (PURSE, Phase::Bet);
                (s.you, s.dealer) = (Hand::NONE, Hand::NONE);
            }
            (Phase::Bet | Phase::Over, KEY_MENU) => deal(api, s),
            (Phase::Bet | Phase::Over, KEY_UP) => s.bet = (s.bet + 10).min(50),
            (Phase::Bet | Phase::Over, KEY_DOWN) => s.bet = s.bet.saturating_sub(10).max(10),
            (Phase::You, 1) => hit(s),
            (Phase::You, 2) => stand(s),
            (Phase::You, 3) if s.you.n == 2 && s.chips >= s.stake => {
                s.chips -= s.stake;
                s.stake *= 2;
                hit(s);
                if s.phase == Phase::You {
                    stand(s);
                }
            }
            _ => return AppResult::Continue,
        },
        AppEvent::Tick { dt_100us } if s.phase == Phase::Dealer => {
            s.time += dt_100us;
            if s.time < PACE {
                return AppResult::Continue;
            }
            s.time = 0;
            if s.dealer.sum() < 17 {
                let c = card(s);
                give(&mut s.dealer, c);
            } else {
                let (you, dealer) = (s.you.sum(), s.dealer.sum());
                if dealer > 21 {
                    end(s, b"DEALER OVER 21: YOU WIN", 2);
                } else if you > dealer {
                    end(s, b"YOU WIN", 2);
                } else if you == dealer {
                    end(s, b"A TIE", 1);
                } else {
                    end(s, b"THE DEALER WINS", 0);
                }
            }
        }
        AppEvent::Draw if s.dirty => {
            s.dirty = false;
            draw(api, s);
            return AppResult::Continue;
        }
        _ => return AppResult::Continue,
    }
    s.dirty = true;
    AppResult::Continue
}

fn card(s: &mut State) -> u8 {
    s.used += 1;
    s.deck[s.used - 1]
}

fn give(hand: &mut Hand, card: u8) {
    if hand.n < MOST {
        hand.cards[hand.n] = card;
        hand.n += 1;
    }
}

fn deal(api: &Api, s: &mut State) {
    s.rng.seed(api);
    // A new deck in time, so it can't run out in a hand.
    if s.used > 52 - 24 {
        for i in 0..52 {
            let k = s.rng.below(i as u32 + 1) as usize;
            s.deck[i] = s.deck[k];
            s.deck[k] = i as u8;
        }
        s.used = 0;
    }
    s.bet = s.bet.min(s.chips / 10 * 10);
    s.stake = s.bet;
    s.chips -= s.bet;
    (s.you, s.dealer) = (Hand::NONE, Hand::NONE);
    for _ in 0..2 {
        let c = card(s);
        give(&mut s.you, c);
        let c = card(s);
        give(&mut s.dealer, c);
    }
    s.phase = Phase::You;
    match (s.you.jack(), s.dealer.jack()) {
        (true, true) => end(s, b"BOTH HAVE BLACKJACK", 1),
        (true, _) => {
            s.chips += s.stake / 2;
            end(s, b"BLACKJACK!", 2);
        }
        (_, true) => end(s, b"DEALER HAS BLACKJACK", 0),
        _ => {}
    }
}

fn hit(s: &mut State) {
    let c = card(s);
    give(&mut s.you, c);
    if s.you.sum() > 21 {
        end(s, b"OVER 21", 0);
    } else if s.you.sum() == 21 {
        stand(s);
    }
}

fn stand(s: &mut State) {
    s.phase = Phase::Dealer;
    s.time = 0;
}

/// You get the stake back `times` over.
fn end(s: &mut State, say: &'static [u8], times: u32) {
    s.chips += s.stake * times;
    s.say = say;
    s.phase = Phase::Over;
}

fn draw(api: &Api, s: &State) {
    let p = pal();
    (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
    title(api, b"BLACKJACK", Line::new().s(b"CHIPS ").n(api, s.chips).as_bytes());
    let bet = Line::new().s(b"BET ").n(api, if matches!(s.phase, Phase::You | Phase::Dealer) { s.stake } else { s.bet });
    if s.you.n == 0 {
        text_center(api, W / 2, 32, bet.as_bytes(), p.accent, p.bg, F9);
        text_center(api, W / 2, 62, b"ARROWS CHANGE THE BET", p.dim, p.bg, F6);
        text_center(api, W / 2, 76, b"CLOSEST TO 21 WINS", p.dim, p.bg, F6);
        text_center(api, W / 2, H - 11, b"MENU DEAL", p.dim, p.bg, F6);
        return;
    }
    let hidden = s.phase == Phase::You;
    hand(api, 17, &s.dealer, hidden);
    hand(api, 65, &s.you, false);
    let dealer = Line::new().s(b"DEALER ").n(api, if hidden { total(&s.dealer.cards[..1]).0 } else { s.dealer.sum() });
    text(api, 6, 48, dealer.as_bytes(), p.dim, p.bg, F6);
    text(api, 6, 96, Line::new().s(b"YOU ").n(api, s.you.sum()).as_bytes(), p.text, p.bg, F6);
    text_right(api, W - 6, 96, bet.as_bytes(), p.dim, p.bg, F6);
    let foot: &[u8] = match s.phase {
        Phase::You if s.you.n == 2 && s.chips >= s.stake => b"1 HIT  2 STAND  3 DOUBLE",
        Phase::You => b"1 HIT  2 STAND",
        Phase::Dealer => b"",
        _ => {
            text_center(api, W / 2, 107, s.say, p.accent, p.bg, F6);
            if s.chips < 10 { b"NO CHIPS  MENU NEW 100" } else { b"MENU DEAL  ARROWS BET" }
        }
    };
    text_center(api, W / 2, H - 10, foot, p.dim, p.bg, F6);
}

/// The cards in a row, closer together when there are many. `hidden` keeps the second one.
fn hand(api: &Api, y: i16, hand: &Hand, hidden: bool) {
    let p = pal();
    let step = if hand.n > 6 { (W - 12 - CARD_W) / (hand.n as i16 - 1) } else { CARD_W + 3 };
    for (i, &c) in hand.cards().iter().enumerate() {
        let x = 6 + i as i16 * step;
        (api.fill_rect)(x - 1, y, CARD_W as u16 + 1, CARD_H as u16, p.bg);
        if hidden && i == 1 {
            (api.fill_rect)(x, y, CARD_W as u16, CARD_H as u16, p.card_hi);
            (api.fill_rect)(x + 3, y + 3, CARD_W as u16 - 6, CARD_H as u16 - 6, p.line);
            continue;
        }
        let suit = (c / 13) as usize;
        let ink = if suit % 2 == 1 { 0xC000 } else { 0x0000 };
        (api.fill_rect)(x, y, CARD_W as u16, CARD_H as u16, 0xF7BE);
        let rank = c as usize % 13;
        let name: &[u8] = if rank == 9 { b"10" } else { &b"A23456789 JQK"[rank..rank + 1] };
        text(api, x + 2, y + 2, name, ink, 0xF7BE, F6);
        for (dy, row) in SUITS[suit].iter().enumerate() {
            for dx in 0..7 {
                if row >> dx & 1 != 0 {
                    (api.fill_rect)(x + 3 + dx * 2, y + 13 + dy as i16 * 2, 2, 2, ink);
                }
            }
        }
    }
}
