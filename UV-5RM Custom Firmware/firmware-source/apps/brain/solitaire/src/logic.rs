//! SOLITAIRE: Klondike, dealing one card at a time. Every pile has its own key: 1-7 are the
//! columns, 9 the dealt card, 8 the foundations and 0 deals. Press a pile and then where it
//! goes, or the same pile twice to let the game choose. * takes back the last move.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../../shell.rs"]
mod shell;
use shell::{Game, Phase, Shell, TALL};

const PITCH: i16 = if TALL { 18 } else { 22 };
const CARD_W: i16 = PITCH - 2;
const LEFT: i16 = (W - 7 * PITCH + 2) / 2;
const CARD_H: i16 = 14;
const TOP_Y: i16 = BAR + 2;
const TAB_Y: i16 = TOP_Y + CARD_H + 4;
const DEEP: usize = 19;
const WASTE: u8 = 9;
const NONE: u8 = 0xFF;

const FACE: u16 = 0xEF7D;
const BLACK: u16 = 0x0000;
const RED: u16 = 0xC800;
/// Spade, heart, club, diamond: the red ones are odd.
static SUITS: [[u8; 5]; 4] =
    [[0x04, 0x0E, 0x1F, 0x1F, 0x04], [0x0A, 0x1F, 0x1F, 0x0E, 0x04], [0x0E, 0x0E, 0x1F, 0x15, 0x04], [0x04, 0x0E, 0x1F, 0x0E, 0x04]];

/// A card is its suit times 13 plus its rank, with the ace as 0.
#[derive(Clone, Copy)]
struct Table {
    col: [[u8; DEEP]; 7],
    len: [u8; 7],
    /// How many cards at the top of a column are face down.
    down: [u8; 7],
    /// How many cards each suit has on its foundation.
    home: [u8; 4],
    /// The deck: the first `dealt` cards have been turned over.
    deck: [u8; 24],
    deck_len: u8,
    dealt: u8,
}

const EMPTY: Table =
    Table { col: [[0; DEEP]; 7], len: [0; 7], down: [0; 7], home: [0; 4], deck: [0; 24], deck_len: 0, dealt: 0 };

struct Solitaire {
    now: Table,
    before: Table,
    picked: u8,
    time: u32,
    /// Bits 0-6 for the columns and 7 for the row above them.
    dirty: u8,
    drawn_secs: u32,
}

static mut SHELL: Shell = Shell::new();
static mut GAME: Solitaire = Solitaire { now: EMPTY, before: EMPTY, picked: NONE, time: 0, dirty: 0xFF, drawn_secs: 0 };

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    unsafe { shell::run(&mut *core::ptr::addr_of_mut!(GAME), &mut *core::ptr::addr_of_mut!(SHELL), api, ev) }
}

fn rank(card: u8) -> u8 {
    card % 13
}

fn suit(card: u8) -> usize {
    (card / 13) as usize
}

impl Table {
    /// The free card of a column (0-6) or of the dealt cards (WASTE).
    #[inline(never)]
    fn top(&self, pile: u8) -> Option<u8> {
        if pile == WASTE {
            return self.dealt.checked_sub(1).map(|i| self.deck[i as usize]);
        }
        let c = pile as usize;
        self.len[c].checked_sub(1).map(|i| self.col[c][i as usize])
    }

    #[inline(never)]
    fn take(&mut self, pile: u8) {
        if pile == WASTE {
            let at = self.dealt as usize - 1;
            // A plain loop: the library's version is a kilobyte and a half.
            for i in at..self.deck.len() - 1 {
                let next = self.deck[i + 1];
                unsafe { core::ptr::write_volatile(&mut self.deck[i], next) };
            }
            self.dealt -= 1;
            self.deck_len -= 1;
        } else {
            self.cut(pile as usize, self.len[pile as usize] - 1);
        }
    }

    /// Shortens a column and turns over the card that is now free.
    #[inline(never)]
    fn cut(&mut self, c: usize, len: u8) {
        self.len[c] = len;
        if len > 0 && self.down[c] >= len {
            self.down[c] = len - 1;
        }
    }

    #[inline(never)]
    fn fits(&self, card: u8, c: usize) -> bool {
        match self.top(c as u8) {
            None => rank(card) == 12,
            Some(on) => rank(on) == rank(card) + 1 && (suit(on) ^ suit(card)) & 1 != 0,
        }
    }

    #[inline(never)]
    fn to_home(&mut self, pile: u8) -> bool {
        match self.top(pile) {
            Some(card) if self.home[suit(card)] == rank(card) => {
                self.home[suit(card)] += 1;
                self.take(pile);
                true
            }
            _ => false,
        }
    }

    #[inline(never)]
    fn push(&mut self, c: usize, card: u8) {
        self.col[c][self.len[c] as usize] = card;
        self.len[c] += 1;
    }

    /// Moves the dealt card, or as much of a column as fits, onto column `to`.
    #[inline(never)]
    fn to_column(&mut self, from: u8, to: usize) -> bool {
        if from == WASTE {
            return match self.top(WASTE) {
                Some(card) if self.fits(card, to) => {
                    self.take(WASTE);
                    self.push(to, card);
                    true
                }
                _ => false,
            };
        }
        let f = from as usize;
        for i in self.down[f]..self.len[f] {
            // Moving a whole column to an empty one changes nothing.
            if self.fits(self.col[f][i as usize], to) && !(i == 0 && self.len[to] == 0) {
                for k in i..self.len[f] {
                    self.push(to, self.col[f][k as usize]);
                }
                self.cut(f, i);
                return true;
            }
        }
        false
    }

    /// The move a second press of the same key makes.
    fn best(&mut self, from: u8) -> bool {
        self.to_home(from)
            // Onto another card first, and onto an empty column only after that.
            || (0..14).any(|i| {
                let to = i % 7;
                to != from as usize && (self.len[to] == 0) == (i > 6) && self.to_column(from, to)
            })
    }
}

impl Solitaire {
    #[inline(never)]
    fn act(&mut self, api: &Api, sh: &mut Shell, act: &dyn Fn(&mut Table) -> bool) -> bool {
        let old = self.now;
        if !act(&mut self.now) {
            return false;
        }
        self.before = old;
        self.picked = NONE;
        self.dirty = 0xFF;
        if self.now.home == [13; 4] {
            sh.end::<Self>(api, true, b"YOU WIN!", Some(self.time / 10_000), 1500);
        }
        true
    }

    fn pick(&mut self, pile: u8) {
        self.picked = if self.now.top(pile).is_some() { pile } else { NONE };
        self.dirty = 0xFF;
    }

    fn x(c: usize) -> i16 {
        LEFT + c as i16 * PITCH
    }
}

/// One card. `h` is how much of it shows.
#[inline(never)]
fn card(api: &Api, x: i16, y: i16, card: u8, h: i16, picked: bool) {
    let face = if picked { 0xFF2C } else { FACE };
    (api.fill_rect)(x, y, CARD_W as u16, h as u16, BLACK);
    (api.fill_rect)(x, y, CARD_W as u16 - 1, h as u16 - 1, face);
    let ink = if suit(card) & 1 != 0 { RED } else { BLACK };
    if h > 5 {
        let r = rank(card);
        if r == 9 {
            text(api, x + 1, y + 1, b"1", ink, face, F5);
            text(api, x + 5, y + 1, b"0", ink, face, F5);
        } else {
            text(api, x + 2, y + 1, &b"A23456789 JQK"[r as usize..][..1], ink, face, F5);
        }
        glyph(api, x + CARD_W - 7, y + 2, suit(card), ink);
        // Narrow cards stop at the last row that shows.
        if h < 9 {
            (api.fill_rect)(x, y + h - 1, CARD_W as u16, 1, BLACK);
        }
    }
}

#[inline(never)]
fn glyph(api: &Api, x: i16, y: i16, suit: usize, ink: u16) {
    for (row, bits) in SUITS[suit].iter().enumerate() {
        for col in 0..5 {
            if bits & 0x10 >> col != 0 {
                (api.fill_rect)(x + col, y + row as i16, 1, 1, ink);
            }
        }
    }
}

fn back(api: &Api, x: i16, y: i16, h: i16) {
    let p = pal();
    (api.fill_rect)(x, y, CARD_W as u16, h as u16, p.bg);
    (api.fill_rect)(x, y, CARD_W as u16 - 1, h as u16 - 1, p.accent);
}

#[inline(never)]
fn slot(api: &Api, x: i16, y: i16) {
    let p = pal();
    (api.fill_rect)(x, y, CARD_W as u16 - 1, CARD_H as u16 - 1, p.line);
    (api.fill_rect)(x + 1, y + 1, CARD_W as u16 - 3, CARD_H as u16 - 3, p.bg);
}

impl Game for Solitaire {
    const PKG: &'static [u8] = b"BRAIN GAMES";
    const ID: u8 = 1;
    const TITLE: &'static [u8] = b"SOLITAIRE";
    const HELP: [&'static [u8]; 2] = [b"1-7 COLS 0 DEAL", b"9 DEALT 8 HOME"];
    const TIME: bool = true;

    fn start(&mut self, sh: &mut Shell) {
        let mut cards = [0u8; 52];
        for i in 0..52 {
            let j = sh.rng.below(i as u32 + 1) as usize;
            cards[i] = cards[j];
            cards[j] = i as u8;
        }
        self.now = EMPTY;
        let mut next = 0;
        for c in 0..7 {
            for _ in 0..=c {
                self.now.push(c, cards[next]);
                next += 1;
            }
            self.now.down[c] = c as u8;
        }
        self.now.deck.copy_from_slice(&cards[28..]);
        self.now.deck_len = 24;
        self.before = self.now;
        self.picked = NONE;
        self.time = 0;
    }

    fn key(&mut self, api: &Api, sh: &mut Shell, id: u8, kind: u8) {
        if kind != PRESS {
            return;
        }
        let from = self.picked;
        match id {
            0 => {
                self.act(api, sh, &|t| {
                    t.dealt = if t.dealt == t.deck_len { 0 } else { t.dealt + 1 };
                    t.deck_len > 0
                });
            }
            1..=7 | WASTE => {
                let pile = if id == WASTE { WASTE } else { id - 1 };
                if from == pile {
                    if !self.act(api, sh, &|t| t.best(from)) {
                        self.picked = NONE;
                        self.dirty = 0xFF;
                    }
                } else if from == NONE || pile == WASTE || !self.act(api, sh, &|t| t.to_column(from, pile as usize)) {
                    self.pick(pile);
                }
            }
            8 if from != NONE => {
                self.act(api, sh, &|t| t.to_home(from));
            }
            // With nothing picked, sends up every card that can go.
            8 => {
                self.act(api, sh, &|t| {
                    let mut any = false;
                    while (0..7).chain([WASTE]).any(|pile| t.to_home(pile)) {
                        any = true;
                    }
                    any
                });
            }
            KEY_STAR => {
                self.now = self.before;
                self.picked = NONE;
                self.dirty = 0xFF;
            }
            _ => {}
        }
    }

    fn tick(&mut self, _: &Api, _: &mut Shell, dt: u32) {
        self.time += dt;
    }

    fn draw(&mut self, api: &Api, sh: &Shell, full: bool) {
        let p = pal();
        let secs = self.time / 10_000;
        if full || secs != self.drawn_secs {
            self.drawn_secs = secs;
            shell::clock(api, secs);
        }
        let dirty = if full { 0xFF } else { self.dirty };
        self.dirty = 0;
        if dirty == 0 || sh.phase == Phase::Ready {
            return;
        }
        let t = &self.now;
        // The deck, the dealt card, and the four foundations over the last columns.
        slot(api, Self::x(0), TOP_Y);
        if t.dealt < t.deck_len {
            back(api, Self::x(0), TOP_Y, CARD_H);
        }
        slot(api, Self::x(1), TOP_Y);
        if let Some(c) = t.top(WASTE) {
            card(api, Self::x(1), TOP_Y, c, CARD_H, self.picked == WASTE);
        }
        for s in 0..4 {
            let x = Self::x(3 + s);
            slot(api, x, TOP_Y);
            if t.home[s] > 0 {
                card(api, x, TOP_Y, s as u8 * 13 + t.home[s] - 1, CARD_H, false);
            } else {
                glyph(api, x + CARD_W / 2 - 3, TOP_Y + 4, s, p.dim);
            }
        }
        for c in 0..7 {
            let x = Self::x(c);
            let (len, down) = (t.len[c] as i16, t.down[c] as i16);
            let up = len - down;
            // Long columns squeeze together to fit the screen.
            let step = if up > 1 { ((H - TAB_Y - CARD_H - down * 3) / (up - 1)).min(10) } else { 10 };
            let mut y = TAB_Y;
            for i in 0..len {
                if i < down {
                    back(api, x, y, 3);
                    y += 3;
                } else {
                    let h = if i == len - 1 { CARD_H } else { step };
                    card(api, x, y, t.col[c][i as usize], h, self.picked == c as u8);
                    // The text of a squeezed card runs under the next one.
                    y += h;
                }
            }
            if y < H {
                (api.fill_rect)(x, y, CARD_W as u16, (H - y) as u16, p.bg);
            }
            if len == 0 {
                slot(api, x, TAB_Y);
            }
        }
    }
}
