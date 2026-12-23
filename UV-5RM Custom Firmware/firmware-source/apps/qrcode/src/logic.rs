//! QR CODE: type a call sign, a web address or a short text, and phones can read it off the
//! screen. Capital letters, numbers and some signs, at the lowest level of repair, in the two
//! smallest sizes.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[path = "../../folder/typing.rs"]
mod typing;
use typing::Typing;

const SIGNS: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
const MOST: usize = 47;
/// Low repair and pattern 0, with their own check bits.
const FORMAT: u32 = 0b111_0111_1100_0100;

/// Multiplies in the field the check bytes use.
fn times(a: u8, b: u8) -> u8 {
    let mut z = 0u8;
    for i in (0..8).rev() {
        z = (z << 1) ^ if z & 0x80 != 0 { 0x1D } else { 0 };
        if b >> i & 1 != 0 {
            z ^= a;
        }
    }
    z
}

struct Bits {
    bytes: [u8; 44],
    n: usize,
}

impl Bits {
    fn put(&mut self, v: u32, bits: u32) {
        for i in (0..bits).rev() {
            if v >> i & 1 != 0 {
                self.bytes[self.n / 8] |= 0x80 >> (self.n % 8);
            }
            self.n += 1;
        }
    }
}

/// The dots of the code, a row in each number with x = 0 in the lowest bit, and its size.
pub fn code(words: &[u8]) -> ([u32; 25], usize) {
    let (n, data, check) = if words.len() <= 25 { (21, 19, 7) } else { (25, 34, 10) };
    let mut b = Bits { bytes: [0; 44], n: 0 };
    b.put(0b0010, 4);
    b.put(words.len() as u32, 9);
    let sign = |c: u8| SIGNS.iter().position(|&s| s == c).unwrap_or(36) as u32;
    for two in words.chunks(2) {
        match two {
            [a, b2] => b.put(sign(*a) * 45 + sign(*b2), 11),
            [a] => b.put(sign(*a), 6),
            _ => {}
        }
    }
    b.n = (b.n + 4).min(data * 8);
    let mut fill = 0xEC;
    for i in b.n.div_ceil(8)..data {
        b.bytes[i] = fill;
        fill ^= 0xEC ^ 0x11;
    }
    // The check bytes: what's left after dividing by (x - 1)(x - 2)(x - 4)...
    let mut by = [0u8; 10];
    by[check - 1] = 1;
    let mut root = 1;
    for _ in 0..check {
        for j in 0..check {
            by[j] = times(by[j], root) ^ if j + 1 < check { by[j + 1] } else { 0 };
        }
        root = times(root, 2);
    }
    let mut left = [0u8; 10];
    for i in 0..data {
        let f = b.bytes[i] ^ left[0];
        for j in 0..check {
            left[j] = times(by[j], f) ^ if j + 1 < check { left[j + 1] } else { 0 };
        }
    }
    b.bytes[data..data + check].copy_from_slice(&left[..check]);

    let mut dots = [0u32; 25];
    let mut set = |x: usize, y: usize| dots[y] |= 1 << x;
    let far = |x: usize, y: usize, cx: usize, cy: usize| x.abs_diff(cx).max(y.abs_diff(cy));
    // Everything that isn't data: three corners, two dotted lines, and a small square.
    let fixed = |x: usize, y: usize| {
        x < 9 && (y < 9 || y >= n - 8) || x >= n - 8 && y < 9 || x == 6 || y == 6 || n == 25 && far(x, y, 18, 18) <= 2
    };
    for y in 0..n {
        for x in 0..n {
            let corner = far(x, y, 3, 3).min(far(x, y, n - 4, 3)).min(far(x, y, 3, n - 4));
            let line = (x == 6 && (8..n - 8).contains(&y) || y == 6 && (8..n - 8).contains(&x)) && (x + y) % 2 == 0;
            let small = n == 25 && matches!(far(x, y, 18, 18), 0 | 2);
            if corner < 2 || corner == 3 || line || small {
                set(x, y);
            }
        }
    }
    set(8, n - 8);
    for i in 0..15 {
        if FORMAT >> i & 1 == 0 {
            continue;
        }
        match i {
            0..=5 => set(8, i),
            6 | 7 => set(8, i + 1),
            8 => set(7, 8),
            _ => set(14 - i, 8),
        }
        if i < 8 { set(n - 1 - i, 8) } else { set(8, n - 15 + i) }
    }
    // The data goes up and down in columns of two, from the right.
    let mut at = 0;
    let mut right = n - 1;
    loop {
        if right == 6 {
            right = 5;
        }
        for v in 0..n {
            let y = if (right + 1) & 2 == 0 { n - 1 - v } else { v };
            for x in [right, right - 1] {
                if !fixed(x, y) {
                    let bit = at < (data + check) * 8 && b.bytes[at / 8] & 0x80 >> (at % 8) != 0;
                    at += 1;
                    if bit != ((x + y) % 2 == 0) {
                        set(x, y);
                    }
                }
            }
        }
        if right < 2 {
            break;
        }
        right -= 2;
    }
    (dots, n)
}

struct State {
    words: Typing<MOST>,
    show: bool,
    full: bool,
    dirty: bool,
}

const EMPTY: State = State { words: Typing::new(), show: false, full: true, dirty: true };
static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => *s = EMPTY,
        AppEvent::Leave => (api.set_backlight_hold)(false),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } if !s.show => return AppResult::Exit,
        AppEvent::Key { id, kind: SINGLE } => {
            match id {
                _ if s.show => (s.show, s.full) = (false, true),
                0..=9 => s.words.press(id),
                KEY_POUND => s.words.back(),
                KEY_STAR => s.words = Typing::new(),
                KEY_MENU if !s.words.text().is_empty() => (s.show, s.full) = (true, true),
                _ => {}
            }
            // The light stays on for the camera.
            (api.set_backlight_hold)(s.show);
            s.dirty = true;
        }
        AppEvent::Tick { dt_100us } => s.dirty |= s.words.tick(dt_100us),
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if s.show {
        if core::mem::replace(&mut s.full, false) {
            let (dots, n) = code(s.words.text());
            let size = 4;
            let (left, top) = ((W - n as i16 * size) / 2, (H - n as i16 * size) / 2);
            // Black on white in every theme, or phones can't read it.
            (api.fill_rect)(0, 0, W as u16, H as u16, 0xFFFF);
            for (y, row) in dots[..n].iter().enumerate() {
                for x in (0..n).filter(|x| row >> x & 1 != 0) {
                    (api.fill_rect)(left + x as i16 * size, top + y as i16 * size, size as u16, size as u16, 0);
                }
            }
        }
        return;
    }
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"QR CODE", b"");
        text(api, 8, H - 33, b"1 FOR . - / :  0 SPACE", p.dim, p.bg, F6);
        text(api, 8, H - 22, b"# RUB OUT   * CLEAR", p.dim, p.bg, F6);
        text(api, 8, H - 11, b"MENU SHOW THE CODE", p.dim, p.bg, F6);
        s.dirty = true;
    }
    if !core::mem::replace(&mut s.dirty, false) {
        return;
    }
    (api.fill_rect)(8, 18, 150, 74, p.bg);
    let words = s.words.text();
    if words.is_empty() {
        text(api, 8, 24, b"TYPE A CALL SIGN,", p.dim, p.bg, F6);
        text(api, 8, 36, b"AN ADDRESS OR A TEXT", p.dim, p.bg, F6);
        return;
    }
    for (i, line) in words.chunks(16).enumerate() {
        text(api, 8, 20 + i as i16 * 20, line, p.text, p.bg, F9);
    }
    let n = words.len() as i16;
    if n < MOST as i16 {
        let color = if s.words.open() { p.warn } else { p.accent };
        (api.fill_rect)(8 + n % 16 * 9, 36 + n / 16 * 20, 8, 2, color);
    }
    let left = Line::new().n(api, (MOST - words.len()) as u32).s(b" LEFT");
    text_right(api, 152, 82, left.as_bytes(), p.dim, p.bg, F6);
}
