//! CALCULATOR: antenna lengths, power, standing wave ratio and the radio horizon. The
//! arrows change the page, 0-9 type, * is the point and # rubs out.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const TALL: bool = H > W;
const PAGES: usize = 4;
const TYPED: usize = 7;
const ENTRY_Y: i16 = BAR + 6;
const ROW_Y: i16 = ENTRY_Y + 28;
const ROW_H: i16 = if TALL { 20 } else { 15 };
const VALUE_X: i16 = if TALL { 60 } else { 66 };

struct Page {
    title: &'static [u8],
    ask: &'static [u8],
    start: &'static [u8],
}

static PAGE: [Page; PAGES] = [
    Page { title: b"ANTENNA", ask: b"MHZ", start: b"" },
    Page { title: b"POWER", ask: b"WATTS", start: b"5" },
    Page { title: b"SWR", ask: b"TO 1", start: b"1.5" },
    Page { title: b"HORIZON", ask: b"FT HIGH", start: b"6" },
];

struct State {
    page: usize,
    typed: [u8; TYPED],
    len: usize,
    /// The first key replaces the number a page opens with.
    fresh: bool,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State { page: 0, typed: [0; TYPED], len: 0, fresh: true, full: true, dirty: true };

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => open(api, s, 0),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return to_menu(api, 1),
        AppEvent::Key { id, kind: PRESS } => key(api, s, id),
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn open(api: &Api, s: &mut State, page: usize) {
    s.page = page;
    s.fresh = true;
    s.full = true;
    s.dirty = true;
    let mut start = PAGE[page].start;
    let mut f = [0u8; 16];
    if page == 0 {
        // The home screen's frequency.
        let len = (api.fmt_freq)((api.get_master_freq)(), f.as_mut_ptr()) as usize;
        start = &f[..len.min(TYPED)];
    }
    s.len = start.len();
    s.typed[..start.len()].copy_from_slice(start);
}

fn key(api: &Api, s: &mut State, id: u8) {
    if matches!(id, 0..=9 | KEY_STAR) && core::mem::replace(&mut s.fresh, false) {
        s.len = 0;
    }
    match id {
        KEY_UP => open(api, s, (s.page + PAGES - 1) % PAGES),
        KEY_DOWN | KEY_MENU => open(api, s, (s.page + 1) % PAGES),
        KEY_POUND => {
            s.len = s.len.saturating_sub(1);
            s.fresh = false;
        }
        KEY_STAR if s.typed[..s.len].contains(&b'.') => {}
        0..=9 | KEY_STAR if s.len < TYPED => {
            s.typed[s.len] = if id == KEY_STAR { b'.' } else { b'0' + id };
            s.len += 1;
        }
        _ => {}
    }
    s.dirty = true;
}

/// The typed number in thousandths.
fn value(typed: &[u8]) -> u32 {
    let mut v = 0u32;
    let mut places = 0;
    let mut point = false;
    for &c in typed {
        if c == b'.' {
            point = true;
        } else if places < 3 {
            v = v * 10 + (c - b'0') as u32;
            places += u32::from(point);
        }
    }
    v.saturating_mul([1000, 100, 10, 1][places as usize])
}

/// 1000 times the base-10 logarithm.
fn log(v: u32) -> i32 {
    let zeros = v.max(1).leading_zeros();
    let mut whole = 31 - zeros;
    let mut m = (v.max(1) << zeros) as u64;
    // One bit of the base-2 logarithm for each time it's squared.
    for _ in 0..16 {
        m = m * m >> 31;
        whole <<= 1;
        if m >> 32 != 0 {
            m >>= 1;
            whole |= 1;
        }
    }
    ((whole as u64 * 30_103 / 100 + 32_768) >> 16) as i32
}

fn root(v: u32) -> u32 {
    let (mut r, mut bit, mut left) = (0u32, 1u32 << 30, v);
    while bit != 0 {
        if left >= r + bit {
            left -= r + bit;
            r = (r >> 1) + bit;
        } else {
            r >>= 1;
        }
        bit >>= 2;
    }
    r
}

/// A row of results: `v` with `places` decimals, and its unit.
fn result(api: &Api, row: i16, name: &[u8], v: i32, places: u32, unit: &[u8]) {
    let p = pal();
    let y = ROW_Y + row * ROW_H;
    text(api, 6, y, name, p.dim, p.bg, F6);
    let scale = [1, 10, 100][places as usize];
    let size = v.unsigned_abs();
    let mut line = Line::new().s(if v < 0 { b"-" } else { b"" }).n(api, size / scale);
    if places > 0 {
        line = line.s(b".");
        if places == 2 && size % 100 < 10 {
            line = line.s(b"0");
        }
        line = line.n(api, size % scale);
    }
    let shown = line.s(b" ").s(unit);
    text(api, VALUE_X, y, shown.as_bytes(), p.text, p.bg, F6);
}

/// A length in centimeters and inches on one row.
fn length(api: &Api, row: i16, name: &[u8], mm: u32) {
    let p = pal();
    let y = ROW_Y + row * ROW_H;
    text(api, 6, y, name, p.dim, p.bg, F6);
    let inches = mm * 100 / 254;
    let cm = Line::new().n(api, mm / 10).s(b".").n(api, mm % 10);
    let inch = Line::new().n(api, inches / 10).s(b".").n(api, inches % 10);
    text_right(api, if TALL { 82 } else { 100 }, y, cm.as_bytes(), p.text, p.bg, F6);
    text_right(api, W - 6, y, inch.as_bytes(), p.accent, p.bg, F6);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, BAR, W as u16, (H - BAR) as u16, p.bg);
        bar(api, PAGE[s.page].title);
        let at = Line::new().n(api, s.page as u32 + 1).s(b"/4");
        text_right(api, W - 4, 2, at.as_bytes(), p.dim, p.card, F6);
        text(api, 6, H - 11, b"ARROWS PAGE * POINT", p.dim, p.bg, F6);
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    (api.fill_rect)(4, ENTRY_Y, W as u16 - 8, 22, p.card);
    let typed = &s.typed[..s.len];
    text(api, 8, ENTRY_Y + 2, typed, p.text, p.card, F9);
    let x = 8 + s.len as i16 * 9;
    if !s.fresh {
        (api.fill_rect)(x, ENTRY_Y + 3, 1, 16, p.accent);
    }
    text_right(api, W - 8, ENTRY_Y + 6, PAGE[s.page].ask, p.dim, p.card, F6);
    (api.fill_rect)(0, ROW_Y, W as u16, (H - 12 - ROW_Y) as u16, p.bg);
    let v = value(typed);
    match s.page {
        0 if v >= 1_000 => {
            // The speed of light over the frequency; real antennas are about 5% shorter.
            let wave = 299_792_458 / v;
            let wire = wave * 95 / 100;
            text_right(api, if TALL { 82 } else { 100 }, ROW_Y, b"CM", p.dim, p.bg, F5);
            text_right(api, W - 6, ROW_Y, b"INCHES", p.dim, p.bg, F5);
            length(api, 1, b"1/4", wire / 4);
            length(api, 2, b"1/2", wire / 2);
            length(api, 3, b"5/8", wire * 5 / 8);
            if TALL {
                length(api, 4, b"WAVE", wave);
            }
        }
        1 if v > 0 => {
            result(api, 0, b"LEVEL", (log(v) + 5) / 10, 1, b"DBM");
            result(api, 1, b"VOLTS", root(v.saturating_mul(5)) as i32, 1, b"IN 50");
            let over = log(v) - log(5_000);
            result(api, 2, b"VS 5 W", (over + 5 * over.signum()) / 10, 1, b"DB");
        }
        2 if v > 1_000 => {
            let (up, down) = (v.saturating_add(1000), v - 1000);
            let g = (down as u64 * 65_536 / up as u64) as u32;
            result(api, 0, b"LOST", ((g as u64 * g as u64 * 1000 + (1 << 31)) >> 32) as i32, 1, b"% BACK");
            result(api, 1, b"RETURN", (log(up) - log(down) + 2) / 5, 1, b"DB");
            // The part that gets through is 4s / (s + 1)^2.
            let loss = 2 * log(up) - log(v.saturating_mul(4)) - 3_000;
            result(api, 2, b"LOSS", loss.max(0), 2, b"DB");
        }
        2 if v == 1_000 => {
            text(api, 6, ROW_Y, b"PERFECT MATCH", p.ok, p.bg, F6);
        }
        3 if v > 0 => {
            // 1.415 miles for the square root of the height in feet.
            let miles = root((v as u64 * 2002 / 10_000) as u32);
            result(api, 0, b"GROUND", miles as i32, 1, b"MI");
            result(api, 1, b"", (miles * 1609 / 1000) as i32, 1, b"KM");
            result(api, 2, b"SAME HT", (miles * 2) as i32, 1, b"MI");
        }
        _ => {
            text(api, 6, ROW_Y, b"TYPE A NUMBER", p.dim, p.bg, F6);
        }
    }
}
