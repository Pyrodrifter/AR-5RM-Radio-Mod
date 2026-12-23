//! Shared pieces for the ARCADE and PUZZLES game packs: key names, themed
//! text and panels, a small RNG, the game menu (segment 0 of each pack) and
//! high scores kept in the pack's own app slot.
//!
//! Games are silent on purpose: `Api::tone_on` keys the transmitter, so it
//! must never be used for sound effects.
#![no_std]
#![allow(unexpected_cfgs)]

use bf5rh_abi::{Api, AppEvent, AppResult, ListRow};
pub use app_theme::{load as load_theme, pal};

pub mod scores;

/// How many games come before this pack's in GAMES, the app that holds all of them
/// (`source-changes/pack_games.py` builds the games for it). 0 in the packs themselves.
pub const FIRST: u8 = match option_env!("GAMES_FIRST") {
    Some(s) => {
        let (s, mut n, mut i) = (s.as_bytes(), 0, 0);
        while i < s.len() {
            n = n * 10 + s[i] - b'0';
            i += 1;
        }
        n
    }
    None => 0,
};

pub const W: i16 = 160;
pub const H: i16 = 128;
/// Height of the title bar every game draws at the top.
pub const BAR: i16 = 14;

pub const KEY_STAR: u8 = 10;
pub const KEY_POUND: u8 = 11;
pub const KEY_MENU: u8 = 12;
pub const KEY_EXIT: u8 = 13;
pub const KEY_UP: u8 = 14;
pub const KEY_DOWN: u8 = 15;

pub const PRESS: u8 = 0;
pub const RELEASE: u8 = 1;
pub const SINGLE: u8 = 2;
pub const LONG: u8 = 3;
pub const REPEAT: u8 = 4;

/// Fonts: 5x8, 6x10, 9x18.
pub const F5: u8 = 0;
pub const F6: u8 = 1;
pub const F9: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    /// Phone-style: 2/4/6/8, and the arrow keys for up and down.
    pub fn of_key(id: u8) -> Option<Dir> {
        match id {
            2 | KEY_UP => Some(Dir::Up),
            8 | KEY_DOWN => Some(Dir::Down),
            4 => Some(Dir::Left),
            6 => Some(Dir::Right),
            _ => None,
        }
    }

    pub fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }

    pub fn dx(self) -> i16 {
        match self {
            Dir::Left => -1,
            Dir::Right => 1,
            _ => 0,
        }
    }

    pub fn dy(self) -> i16 {
        match self {
            Dir::Up => -1,
            Dir::Down => 1,
            _ => 0,
        }
    }
}

pub fn advance(font: u8) -> i16 {
    match font {
        F5 => 5,
        F6 => 6,
        _ => 9,
    }
}

#[inline(never)]
pub fn text(api: &Api, x: i16, y: i16, s: &[u8], fg: u16, bg: u16, font: u8) -> i16 {
    (api.draw_text)(x, y, s.as_ptr(), s.len() as u16, fg, bg, font) as i16
}

pub fn text_center(api: &Api, cx: i16, y: i16, s: &[u8], fg: u16, bg: u16, font: u8) {
    text(api, cx - s.len() as i16 * advance(font) / 2, y, s, fg, bg, font);
}

pub fn text_right(api: &Api, right: i16, y: i16, s: &[u8], fg: u16, bg: u16, font: u8) {
    text(api, right - s.len() as i16 * advance(font), y, s, fg, bg, font);
}

/// A decimal number, formatted by the firmware so apps don't pull in core::fmt.
pub struct Num {
    buf: [u8; 10],
    len: u8,
}

impl Num {
    pub fn new(api: &Api, v: u32) -> Num {
        let mut buf = [0; 10];
        let len = (api.fmt_u32)(v, buf.as_mut_ptr()) as u8;
        Num { buf, len: len.min(10) }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.buf[..self.len as usize]
    }
}

/// A short line of text built from pieces, e.g. `Line::new().s(b"SCORE ").n(api, 120)`.
pub struct Line {
    buf: [u8; 20],
    len: u8,
}

impl Line {
    pub fn new() -> Line {
        Line { buf: [0; 20], len: 0 }
    }

    pub fn s(mut self, s: &[u8]) -> Line {
        let at = self.len as usize;
        let n = s.len().min(self.buf.len() - at);
        self.buf[at..at + n].copy_from_slice(&s[..n]);
        self.len += n as u8;
        self
    }

    pub fn n(self, api: &Api, v: u32) -> Line {
        let num = Num::new(api, v);
        self.s(num.as_bytes())
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.buf[..self.len as usize]
    }
}

/// The title bar with `title` on the left.
#[inline(never)]
pub fn bar(api: &Api, title: &[u8]) {
    let p = pal();
    (api.fill_rect)(0, 0, W as u16, BAR as u16, p.card);
    text(api, 4, 2, title, p.text, p.card, F6);
}

/// A right-aligned value in the title bar, with a small dim label before it.
/// Clears `clear_w` pixels first so a shorter number leaves nothing behind.
#[inline(never)]
pub fn bar_value(api: &Api, label: &[u8], v: u32, clear_w: i16) {
    let p = pal();
    (api.fill_rect)(W - clear_w, 0, clear_w as u16, BAR as u16, p.card);
    let n = Num::new(api, v);
    let digits = n.as_bytes();
    let x = W - 4 - digits.len() as i16 * 6;
    text(api, x, 2, digits, p.text, p.card, F6);
    if !label.is_empty() {
        text_right(api, x - 3, 3, label, p.dim, p.card, F5);
    }
}

/// A centred message box over the play field. Each line is (text, colour).
#[inline(never)]
pub fn panel(api: &Api, lines: &[(&[u8], u16)]) {
    let p = pal();
    let mut longest = 0;
    for (s, _) in lines {
        longest = longest.max(s.len() as i16);
    }
    let w = longest * 6 + 16;
    let h = lines.len() as i16 * 12 + 10;
    let x = (W - w) / 2;
    let y = BAR + (H - BAR - h) / 2;
    (api.fill_rect)(x, y, w as u16, h as u16, p.accent);
    (api.fill_rect)(x + 1, y + 1, (w - 2) as u16, (h - 2) as u16, p.card);
    for (i, (s, c)) in lines.iter().enumerate() {
        text_center(api, W / 2, y + 6 + i as i16 * 12, s, *c, p.card, F6);
    }
}

/// xorshift32, seeded from the uptime counter.
pub struct Rng(pub u32);

impl Rng {
    pub const fn new() -> Rng {
        Rng(0x1234_5678)
    }

    pub fn seed(&mut self, api: &Api) {
        self.0 ^= (api.uptime_100us)().wrapping_mul(0x9E37_79B9) | 1;
    }

    pub fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    /// 0..n
    pub fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            0
        } else {
            (self.next() >> 8) % n
        }
    }
}

/// Keys currently held down, tracked from Press/Release events.
pub struct Held(u32);

impl Held {
    pub const fn new() -> Held {
        Held(0)
    }

    pub fn update(&mut self, id: u8, kind: u8) {
        if id < 32 {
            match kind {
                PRESS => self.0 |= 1 << id,
                RELEASE => self.0 &= !(1 << id),
                _ => {}
            }
        }
    }

    pub fn has(&self, id: u8) -> bool {
        id < 32 && self.0 & (1 << id) != 0
    }

    pub fn clear(&mut self) {
        self.0 = 0;
    }
}

/// Back to the pack's menu (segment 0), with the menu cursor on `index`.
pub fn to_menu(api: &Api, index: u8) -> AppResult {
    let index = index + FIRST;
    (api.handoff_write)(&index, 1);
    AppResult::Chain(0)
}

/// One game in a pack's menu. `id` is both its segment number and its
/// high-score id (1..=3). `time` scores are seconds, where lower is better.
pub struct Entry {
    pub name: &'static [u8],
    pub id: u8,
    pub time: bool,
}

struct MenuState {
    sel: u8,
    best: [u32; scores::IDS],
    have: scores::Have,
    dirty: bool,
}

static mut MENU: MenuState = MenuState {
    sel: 0,
    best: [0; scores::IDS],
    have: 0,
    dirty: true,
};

/// Segment 0 of a game pack: lists the games with their best scores.
pub fn menu(api: &Api, ev: AppEvent, title: &[u8], pkg: &[u8], games: &[Entry]) -> AppResult {
    let m = unsafe { &mut *core::ptr::addr_of_mut!(MENU) };
    let n = games.len() as u8;
    match ev {
        AppEvent::Enter => {
            let mut b = [0u8; 1];
            if (api.handoff_read)(b.as_mut_ptr(), 1) == 1 && b[0] < n {
                m.sel = b[0];
            }
            m.have = scores::load(api, pkg, &mut m.best);
            m.dirty = true;
        }
        // Arrows move; 1-3 open a game directly (so 2 and 8 can't also move).
        AppEvent::Key { id, kind } => match (id, kind) {
            (KEY_UP, PRESS | REPEAT) => {
                m.sel = (m.sel + n - 1) % n;
                m.dirty = true;
            }
            (KEY_DOWN, PRESS | REPEAT) => {
                m.sel = (m.sel + 1) % n;
                m.dirty = true;
            }
            // Launch on Single (key up), so the key's release can't reach the game.
            (KEY_MENU | 5, SINGLE) => return AppResult::Chain(games[m.sel as usize].id),
            (1..=3, SINGLE) if id <= n => return AppResult::Chain(games[id as usize - 1].id),
            (KEY_EXIT, SINGLE) => return AppResult::Exit,
            _ => {}
        },
        AppEvent::Draw if m.dirty => {
            m.dirty = false;
            let mut rows = [ListRow {
                label: [0; 16],
                value: [0; 18],
                has_value: true,
                cursor: -1,
            }; 3];
            for (row, g) in rows.iter_mut().zip(games) {
                fill_row(api, row, g, m.have, &m.best);
            }
            (api.draw_list)(
                title.as_ptr(),
                title.len() as u16,
                rows.as_ptr(),
                n as u16,
                0,
                m.sel as u16,
                n as u16,
                false,
            );
        }
        _ => {}
    }
    AppResult::Continue
}

/// A game's row in the list: its name and best score.
#[inline(always)]
pub fn fill_row(api: &Api, row: &mut ListRow, g: &Entry, have: scores::Have, best: &[u32; scores::IDS]) {
    copy(&mut row.label, g.name);
    let id = g.id as usize;
    if have & (1 << id) == 0 {
        copy(&mut row.value, b"-");
    } else {
        let num = Num::new(api, best[id]);
        let at = copy(&mut row.value, if g.time { b"BEST " } else { b"HI " });
        let at = at + copy(&mut row.value[at..], num.as_bytes());
        if g.time {
            copy(&mut row.value[at..], b"S");
        }
    }
}

fn copy(dst: &mut [u8], src: &[u8]) -> usize {
    let n = src.len().min(dst.len());
    dst[..n].copy_from_slice(&src[..n]);
    n
}
