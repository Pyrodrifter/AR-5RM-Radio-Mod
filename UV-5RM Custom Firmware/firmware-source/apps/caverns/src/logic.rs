//! CAVERNS: eight floors down to the crown. Every step is a turn, for you and for them.
//! Walk into something to fight it.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/clip.rs"]
mod clip;

const COLS: usize = 20;
const ROWS: usize = 13;
const T: i16 = 8;
const TOP: i16 = 15;
pub const DEEPEST: u8 = 8;
const MOST: usize = 9;

pub const ROCK: u8 = 0;
pub const FLOOR: u8 = 1;
pub const STAIRS: u8 = 2;
pub const POTION: u8 = 3;
const GOLD: u8 = 4;
const SWORD: u8 = 5;
const SHIELD: u8 = 6;
pub const CROWN: u8 = 7;
/// You've seen this place.
pub const SEEN: u8 = 0x80;

pub type Map = [u8; COLS * ROWS];

#[derive(Clone, Copy)]
pub struct Beast {
    pub at: u8,
    kind: u8,
    /// 0: there is none.
    pub health: i16,
}

/// Name, health, how hard it hits.
static KINDS: [(&[u8], i16, i16); 6] =
    [(b"RAT", 4, 2), (b"BAT", 5, 3), (b"SNAKE", 9, 5), (b"GOBLIN", 13, 6), (b"OGRE", 21, 7), (b"DRAGON", 50, 11)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Ready,
    Play,
    Dead,
    Won,
}

pub struct State {
    pub phase: Phase,
    pub map: Map,
    /// Rooms as left, top, right, bottom.
    rooms: [(u8, u8, u8, u8); 6],
    pub beasts: [Beast; MOST],
    pub at: u8,
    pub floor: u8,
    pub health: i16,
    pub most: i16,
    sword: i16,
    shield: i16,
    pub potions: u8,
    gold: u32,
    level: i16,
    skill: i16,
    note: &'static [u8],
    who: &'static [u8],
    hurt: i16,
    rng: Rng,
    seen: Map,
    full: bool,
    dirty: bool,
}

const NOBODY: Beast = Beast { at: 0, kind: 0, health: 0 };
static mut STATE: State = State {
    phase: Phase::Ready, map: [0; COLS * ROWS], rooms: [(0, 0, 0, 0); 6], beasts: [NOBODY; MOST], at: 0, floor: 1, health: 20, most: 20,
    sword: 0, shield: 0, potions: 1, gold: 0, level: 1, skill: 0, note: b"", who: b"", hurt: 0, rng: Rng::new(), seen: [0; COLS * ROWS],
    full: true, dirty: true,
};

/// For the tests.
#[allow(dead_code)]
pub fn now() -> &'static State {
    unsafe { &*core::ptr::addr_of!(STATE) }
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.rng = Rng::new();
            s.phase = Phase::Ready;
            fresh(s);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: kind @ (PRESS | REPEAT) } => match s.phase {
            Phase::Ready if kind == PRESS => {
                s.rng.seed(api);
                fresh(s);
                s.phase = Phase::Play;
            }
            Phase::Play => {
                if let Some(d) = Dir::of_key(id) {
                    turn(s, Some(d));
                } else if id == 5 && kind == PRESS && s.potions > 0 && s.health < s.most {
                    s.potions -= 1;
                    s.health = (s.health + 10 + s.most / 4).min(s.most);
                    turn(s, None);
                    (s.note, s.who) = (b"THAT FEELS BETTER", b"");
                } else if id == 0 {
                    turn(s, None);
                }
            }
            Phase::Dead | Phase::Won if id == KEY_MENU && kind == PRESS => {
                s.rng.seed(api);
                fresh(s);
                s.phase = Phase::Play;
            }
            _ => {}
        },
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn fresh(s: &mut State) {
    (s.floor, s.health, s.most, s.sword, s.shield, s.potions) = (1, 20, 20, 0, 0, 1);
    (s.gold, s.level, s.skill, s.hurt) = (0, 1, 0, 0);
    dig(s);
}

fn cell(x: u8, y: u8) -> usize {
    y as usize * COLS + x as usize
}

/// A place in a room where nothing is yet.
fn spot(s: &mut State, room: usize) -> usize {
    let (a, b, c, d) = s.rooms[room];
    loop {
        let at = cell(a + s.rng.below((c - a) as u32) as u8, b + s.rng.below((d - b) as u32) as u8);
        if s.map[at] == FLOOR && at != s.at as usize && !s.beasts.iter().any(|m| m.health > 0 && m.at as usize == at) {
            return at;
        }
    }
}

/// Six rooms, two rows of three, with ways between neighbors.
fn dig(s: &mut State) {
    s.map = [ROCK; COLS * ROWS];
    s.beasts = [NOBODY; MOST];
    for i in 0..6 {
        let (left, top) = (1 + i % 3 * 6, 1 + i / 3 * 6);
        let (w, h) = (3 + s.rng.below(3) as u8, 3 + s.rng.below(3) as u8);
        let (x, y) = (left as u8 + s.rng.below(6 - w as u32) as u8, top as u8 + s.rng.below(6 - h as u32) as u8);
        s.rooms[i] = (x, y, x + w, y + h);
        for y in y..y + h {
            for x in x..x + w {
                s.map[cell(x, y)] = FLOOR;
            }
        }
    }
    // One of the crossings may be missing, but never two.
    let skip = s.rng.below(10) as usize;
    for (i, (a, b)) in [(0, 1), (1, 2), (3, 4), (4, 5), (0, 3), (1, 4), (2, 5)].into_iter().enumerate() {
        if i == skip {
            continue;
        }
        let ((ax, ay, bx, by), (cx, cy, dx, dy)) = (s.rooms[a], s.rooms[b]);
        let (mut x, mut y) = (ax + s.rng.below((bx - ax) as u32) as u8, ay + s.rng.below((by - ay) as u32) as u8);
        let (tx, ty) = (cx + s.rng.below((dx - cx) as u32) as u8, cy + s.rng.below((dy - cy) as u32) as u8);
        while (x, y) != (tx, ty) {
            // First along, then across, or the other way round.
            if x != tx && (y == ty || b - a == 1) {
                x = if x < tx { x + 1 } else { x - 1 };
            } else {
                y = if y < ty { y + 1 } else { y - 1 };
            }
            s.map[cell(x, y)] = FLOOR;
        }
    }
    let first = s.rng.below(6) as usize;
    s.at = 0;
    s.at = spot(s, first) as u8;
    let last = (first + 2 + s.rng.below(3) as usize) % 6;
    let end = spot(s, last);
    s.map[end] = if s.floor == DEEPEST { CROWN } else { STAIRS };
    let mut things = [POTION, GOLD, GOLD, 0, 0];
    if s.floor % 2 == 1 {
        things[3] = if s.floor % 4 == 1 { SWORD } else { SHIELD };
    }
    if s.rng.below(2) == 0 {
        things[4] = POTION;
    }
    for thing in things {
        if thing > 0 {
            let room = s.rng.below(6) as usize;
            let at = spot(s, room);
            s.map[at] = thing;
        }
    }
    let count = (3 + s.floor as usize * 2 / 3).min(MOST);
    for i in 0..count {
        let boss = s.floor == DEEPEST && i == 0;
        let room = if boss { last } else { (first + 1 + s.rng.below(5) as usize) % 6 };
        let kind = if boss { 5 } else { (s.rng.below(3) as u8 + s.floor / 2).min(4) };
        let at = spot(s, room) as u8;
        s.beasts[i] = Beast { at, kind, health: KINDS[kind as usize].1 };
    }
    (s.note, s.who, s.full) = (if s.floor == DEEPEST { b"THE CROWN IS NEAR" as &[u8] } else { b"" }, b"", true);
    look(s);
}

fn room_of(s: &State, at: u8) -> Option<usize> {
    let (x, y) = (at % COLS as u8, at / COLS as u8);
    s.rooms.iter().position(|&(a, b, c, d)| x >= a && x < c && y >= b && y < d)
}

/// In the same room, or right beside you.
pub fn sees(s: &State, at: u8) -> bool {
    let (dx, dy) = ((at % 20).abs_diff(s.at % 20), (at / 20).abs_diff(s.at / 20));
    dx.max(dy) <= 1 || room_of(s, at).is_some() && room_of(s, at) == room_of(s, s.at)
}

/// Remembers what can be seen from here: the room with its walls, or the next places.
fn look(s: &mut State) {
    let c = COLS as u8;
    let (x, y) = (s.at % c, s.at / c);
    let (a, b, r, d) = room_of(s, s.at).map_or((x, y, x + 1, y + 1), |i| s.rooms[i]);
    for y in b - 1..d + 1 {
        for x in a - 1..r + 1 {
            s.map[cell(x, y)] |= SEEN;
        }
    }
    s.dirty = true;
}

fn hit(s: &mut State, i: usize) {
    let kind = s.beasts[i].kind as usize;
    s.beasts[i].health -= 2 + s.level + s.sword * 2 + s.rng.below(4) as i16;
    s.who = KINDS[kind].0;
    s.note = b"YOU HIT THE ";
    if s.beasts[i].health <= 0 {
        s.beasts[i].health = 0;
        s.note = b"YOU BEAT THE ";
        s.skill += kind as i16 + 1;
        if s.skill >= s.level * 5 {
            s.skill -= s.level * 5;
            s.level += 1;
            s.most += 5;
            s.health = (s.health + 8).min(s.most);
            (s.note, s.who) = (b"YOU ARE STRONGER NOW", b"");
        }
    }
}

fn turn(s: &mut State, way: Option<Dir>) {
    (s.note, s.who, s.hurt, s.dirty) = (b"", b"", 0, true);
    if let Some(d) = way {
        let to = (s.at as i16 + d.dx() + d.dy() * COLS as i16) as u8;
        if let Some(i) = s.beasts.iter().position(|m| m.health > 0 && m.at == to) {
            hit(s, i);
        } else if s.map[to as usize] & 0x7F != ROCK {
            s.at = to;
            let thing = s.map[to as usize] & 0x7F;
            if thing != FLOOR && thing != STAIRS {
                s.map[to as usize] = FLOOR | SEEN;
            }
            match thing {
                STAIRS => {
                    s.floor += 1;
                    dig(s);
                    return;
                }
                POTION => {
                    s.potions = (s.potions + 1).min(9);
                    s.note = b"A POTION. 5 DRINKS IT";
                }
                GOLD => {
                    s.gold += 5 + s.rng.below(10) + s.floor as u32 * 3;
                    s.note = b"GOLD!";
                }
                SWORD => {
                    s.sword += 1;
                    s.note = b"A BETTER SWORD";
                }
                SHIELD => {
                    s.shield += 1;
                    s.note = b"A BETTER SHIELD";
                }
                CROWN => {
                    (s.phase, s.full) = (Phase::Won, true);
                    return;
                }
                _ => {}
            }
            look(s);
        } else {
            // A wall doesn't cost a turn.
            return;
        }
    }
    for i in 0..MOST {
        beast(s, i);
    }
    if s.health <= 0 {
        s.health = 0;
        (s.phase, s.full) = (Phase::Dead, true);
    }
}

fn beast(s: &mut State, i: usize) {
    let m = s.beasts[i];
    if m.health <= 0 || !sees(s, m.at) {
        return;
    }
    let c = COLS as i16;
    let (dx, dy) = (s.at as i16 % c - m.at as i16 % c, s.at as i16 / c - m.at as i16 / c);
    if dx.abs() + dy.abs() == 1 {
        // One in four misses.
        if s.rng.below(4) > 0 {
            let v = (KINDS[m.kind as usize].2 + s.rng.below(3) as i16 - 1 - s.shield).max(1);
            s.health -= v;
            s.hurt += v;
        }
        return;
    }
    // Bats fly as they like, half of the time.
    let wild = m.kind == 1 && s.rng.below(2) == 0;
    let along = if wild { s.rng.below(2) == 0 } else { dx.abs() > dy.abs() };
    let (sx, sy) = if wild { (s.rng.below(3) as i16 - 1, s.rng.below(3) as i16 - 1) } else { (dx.signum(), dy.signum()) };
    for first in [along, !along] {
        let step = if first { sx } else { sy * c };
        let to = (m.at as i16 + step) as u8;
        let taken = s.beasts.iter().any(|m| m.health > 0 && m.at == to);
        if step != 0 && to != s.at && !taken && s.map[to as usize] & 0x7F != ROCK {
            s.beasts[i].at = to;
            return;
        }
    }
}

/// Eight by eight, the first dot in the highest bit.
static LOOKS: [[u8; 8]; 13] = [
    [0x18, 0x18, 0x7E, 0x99, 0x18, 0x24, 0x24, 0x66], // you
    [0x00, 0xC0, 0xE0, 0xF0, 0x3C, 0x7F, 0x3E, 0x14], // stairs, drawn on their own
    [0x18, 0x18, 0x3C, 0x24, 0x7E, 0x7E, 0x7E, 0x3C], // potion
    [0x00, 0x00, 0x18, 0x3C, 0x7E, 0x7E, 0x3C, 0x00], // gold
    [0x03, 0x07, 0x0E, 0x1C, 0xB8, 0x70, 0x60, 0x90], // sword
    [0x7E, 0x7E, 0x7E, 0x7E, 0x7E, 0x3C, 0x3C, 0x18], // shield
    [0x00, 0x99, 0xDB, 0xFF, 0xFF, 0xFF, 0x00, 0xFF], // crown
    [0x00, 0x00, 0x06, 0x3F, 0x7E, 0xFC, 0x54, 0x80], // rat
    [0x00, 0x81, 0xC3, 0xFF, 0x7E, 0x5A, 0x18, 0x00], // bat
    [0x38, 0x6C, 0x7E, 0x30, 0x1C, 0x06, 0x46, 0x3C], // snake
    [0x42, 0x7E, 0x5A, 0x7E, 0x3C, 0x7E, 0x24, 0x66], // goblin
    [0x3C, 0x7E, 0x5A, 0x7E, 0xFF, 0xFF, 0x7E, 0x66], // ogre
    [0x30, 0x79, 0xDB, 0xFF, 0x3E, 0x7E, 0xFF, 0x66], // dragon
];

fn place(api: &Api, s: &State, i: usize, v: u8) {
    let p = pal();
    let (x, y) = ((i % COLS) as i16 * T, TOP + (i / COLS) as i16 * T);
    let size = T as u16;
    let look = |n: usize, color| {
        let rows = LOOKS[n].map(|r| (r as u16) << 8);
        clip::sprite(api, TOP, x, y, &rows, color);
    };
    let (thing, beast) = (v & 15, v >> 4);
    let bg = if thing == 15 { p.bg } else if thing == ROCK { p.line } else { p.card };
    (api.fill_rect)(x, y, size, size, bg);
    if beast == 7 {
        look(0, if s.hurt > 0 { p.alert } else { p.text });
    } else if beast > 0 {
        look(6 + beast as usize, if beast == 6 { p.alert } else { p.warn });
    } else {
        match thing {
            FLOOR => (api.fill_rect)(x + 3, y + 3, 1, 1, p.line),
            STAIRS => for k in 0..4 {
                (api.fill_rect)(x + k * 2, y + k * 2, (T - k * 2) as u16, 1, p.ok);
            },
            POTION => look(2, 0xC41F),
            GOLD => look(3, 0xFE60),
            SWORD => look(4, 0x867D),
            SHIELD => look(5, 0x867D),
            CROWN => look(6, 0xFE60),
            _ => {}
        }
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    let full = core::mem::replace(&mut s.full, false);
    if full {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"CAVERNS", Line::new().s(b"FLOOR ").n(api, s.floor as u32).as_bytes());
        s.seen = [0xFF; COLS * ROWS];
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    for i in 0..COLS * ROWS {
        // 15 for what you don't know yet, and what stands there: 1 to 6 a beast, 7 you.
        let mut v = if s.map[i] & SEEN != 0 { s.map[i] & 15 } else { 15 };
        if i == s.at as usize {
            v |= 7 << 4;
        } else if let Some(m) = s.beasts.iter().find(|m| m.health > 0 && m.at as usize == i) {
            if sees(s, m.at) {
                v |= (m.kind + 1) << 4;
            }
        }
        if s.seen[i] != v || i == s.at as usize {
            s.seen[i] = v;
            place(api, s, i, v);
        }
    }
    (api.fill_rect)(0, 119, W as u16, 9, p.bg);
    let low = s.health * 4 <= s.most;
    let line = Line::new().n(api, s.health as u32).s(b"/").n(api, s.most as u32);
    let x = text(api, 2, 120, line.as_bytes(), if low { p.alert } else { p.ok }, p.bg, F5);
    if s.note.is_empty() {
        let line = Line::new().s(b"  POTION ").n(api, s.potions as u32).s(b"  GOLD ").n(api, s.gold);
        text(api, x, 120, line.as_bytes(), p.dim, p.bg, F5);
    } else {
        let x = text(api, x + 6, 120, s.note, p.text, p.bg, F5);
        text(api, x, 120, s.who, p.text, p.bg, F5);
    }
    if full {
        let line = Line::new().n(api, s.gold).s(b" GOLD, FLOOR ").n(api, s.floor as u32);
        match s.phase {
            Phase::Ready => panel(api, &[(b"FIND THE CROWN ON", p.text), (b"THE EIGHTH FLOOR", p.text), (b"2 4 6 8 WALK AND FIGHT", p.dim), (b"5 POTION   0 WAIT", p.dim), (b"ANY KEY STARTS", p.text)]),
            Phase::Dead => panel(api, &[(b"YOU ARE DEAD", p.alert), (line.as_bytes(), p.text), (b"MENU AGAIN", p.dim)]),
            Phase::Won => panel(api, &[(b"THE CROWN IS YOURS!", p.ok), (line.as_bytes(), p.text), (b"MENU AGAIN", p.dim)]),
            Phase::Play => {}
        }
    }
}
