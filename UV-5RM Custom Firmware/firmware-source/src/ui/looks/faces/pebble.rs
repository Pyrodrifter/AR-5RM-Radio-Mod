// Pebble: smooth stones on sand, or on your own picture. The large one is your channel, the
// other side is another that lies over its edge, the battery and what is on are small ones,
// and the signal is a path of stepping stones between the two sides. With dual watch on
// there are two large ones.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

/// What the panels here would look like; Pebble's own are in `rounded/`.
pub(super) const MENU: Menu = Menu { title: (0, 14), top: 14, row: 14, gap: 0, left: 6, right: 4, foot: 0, big: false, wheel: false, round: true, edge: (1, 1, 1, 1) };

/// The picture from the CPS, or the plain background.
fn sand(lcd: &mut impl Lcd, app: &mut app::App) {
    use super::backdrop;
    let mut read = |a: u32, b: &mut [u8]| app.storage_mut().read_raw(a, b);
    let there = backdrop::background_present(&mut read);
    backdrop::paint_background(lcd, &mut read, there, 0, 0, W, H, false, theme::t().bg);
}

/// A stone `rx` by `ry` around its middle: rounder than a box, fuller than an ellipse, and
/// darker along its lower right edge.
#[inline(never)]
fn stone(lcd: &mut impl Lcd, (x, y, rx, ry): (i32, i32, i32, i32), c: Rgb565) {
    let cube = |v: i32| v * v * v;
    let half = |dy: i32| {
        let left = cube(64) - cube(dy.abs().min(ry) * 64 / ry);
        (0..=rx).rev().find(|&k| cube(k * 64 / rx) <= left).unwrap_or(0)
    };
    let dark = blend(c, theme::t().bg, 6);
    let d = if ry > 15 { 3 } else { 2 };
    for dy in 1 - ry..ry {
        let w = half(dy);
        // As far as the same stone would go a little further up and left.
        let lit = if dy + d >= ry { -w } else { (half(dy + d) - d).min(w) };
        fill(lcd, x - w, y + dy, w + lit, 1, c);
        fill(lcd, x + lit, y + dy, w - lit + 1, 1, dark);
    }
}

/// A small stone with a few letters.
#[inline(never)]
fn chip(lcd: &mut impl Lcd, (x, y): (i32, i32), s: &str, (ink, c): (Rgb565, Rgb565)) {
    stone(lcd, (x, y, 15, 11), c);
    text(lcd, s, x - s.len() as i32 * 3, y - 5, ink);
}

/// A side's stone and its ink.
fn slab(v: &View, k: usize, idle: Rgb565) -> (Rgb565, Rgb565) {
    let t = theme::t();
    let c = if k == v.main() && typing(&v.snap) { t.warn } else { v.glow(k, idle) };
    (t.bg, c)
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    // The small stones: the battery, and the state.
    let small = |lcd: &mut _, a: (i32, i32), b: (i32, i32)| {
        let (s, c) = volts(app, t.text);
        chip(lcd, a, &s.as_str()[..3], (c, t.card_hi));
        let (s, c) = state(app, &v.snap);
        let on = urgent(&v.snap);
        let s = s.as_str();
        let s = s.strip_prefix("TX ").unwrap_or(s);
        chip(lcd, b, &s[..s.len().min(4)], if on { (t.bg, c) } else { (t.text, t.card_hi) });
    };
    if v.dual() {
        for k in 0..2 {
            let side = &v.snap.sides[k];
            let at = if TALL { ([57, 70][k], [36, 123][k], 55, 35) } else { ([65, 94][k], [31, 96][k], 63, 30) };
            let (x, y, rx, ry) = at;
            if v.has(TITLE | LIVE) {
                let (ink, c) = slab(v, k, if k == i { t.accent } else { t.text });
                stone(lcd, at, c);
                let s = title(app, &v.snap, k);
                let w = 2 * rx - 14;
                let high = if TALL { 32 } else { 21 };
                name(lcd, lines(s.as_str(), if TALL { 7 } else { 12 }, w), (x - w / 2, y - high / 2 - 2, w, high), 14, if TALL { 3 } else { 2 }, Mid, (ink, c));
                cell(lcd, tag(&v.snap, k).as_str(), x - 15, y - ry + 4, 30, Mid, (ink, c));
                let mut s = under(v, k, &s);
                s.write_str(" ").ok();
                s.write_str(shift(side)).ok();
                cell(lcd, s.as_str(), x - 33, y + if TALL { 14 } else { 10 }, 66, Mid, (ink, c));
            }
            if v.has(METER | TITLE | LIVE) {
                // The path is on the stone here.
                let (ink, c) = slab(v, k, if k == i { t.accent } else { t.text });
                for q in 0..LEVELS {
                    let on = q < v.level(k);
                    fill(lcd, x - LEVELS * 5 / 2 + q * 5, y + ry - 7, 3, 3, if on { ink } else { blend(c, t.bg, 4) });
                }
            }
        }
        if v.has(STATUS) {
            if TALL { small(lcd, (109, 80), (17, 80)) } else { small(lcd, (145, 13), (15, 114)) }
        }
        return;
    }
    let side = &v.snap.sides[i];
    // Your stone, the other side's, and the small ones.
    let (main, other) = if TALL { ((63, 47, 61, 45), (71, 136, 55, 22)) } else { ((64, 45, 62, 43), (109, 107, 48, 20)) };
    if v.has(TITLE | LIVE) {
        let (ink, c) = slab(v, i, t.accent);
        let (x, y, _, ry) = main;
        stone(lcd, main, c);
        let s = title(app, &v.snap, i);
        cell(lcd, tag(&v.snap, i).as_str(), x - 15, y - ry + 6, 30, Mid, (ink, c));
        name(lcd, lines(s.as_str(), 7, 104), (x - 53, y - 24, 106, 42), 17, 3, Mid, (ink, c));
        let mut s = under(v, i, &s);
        let tone = tone_text(side);
        for part in [shift(side), tone.as_str()] {
            s.write_str(" ").ok();
            s.write_str(part).ok();
        }
        cell(lcd, s.as_str(), x - 48, y + 22, 96, Mid, (ink, c));
        chip(lcd, if TALL { (109, 101) } else { (145, 67) }, power(side), (t.text, t.card_hi));
    }
    if v.has(TITLE | LIVE) {
        let (ink, c) = slab(v, o, if v.dual() { t.text } else { t.dim });
        let (x, y, rx, ry) = other;
        stone(lcd, other, c);
        let s = title(app, &v.snap, o);
        let w = 2 * rx - if TALL { 28 } else { 26 };
        name(lcd, lines(s.as_str(), 8, w), (x - w / 2 + 4, y - 13, w, 25), 11, 2, Mid, (ink, c));
        // Its letter is on one of its own.
        stone(lcd, (x - rx + 3, y - ry + 5, 8, 8), t.text);
        text(lcd, SIDES[o], x - rx, y - ry, t.bg);
    }
    if v.has(METER | LIVE | TITLE) {
        // From your stone to the other.
        const PATH: [(i32, i32); 7] = if TALL {
            [(7, 98), (6, 106), (7, 115), (8, 125), (6, 136), (9, 147), (20, 155)]
        } else {
            [(8, 90), (6, 98), (9, 107), (17, 114), (27, 119), (39, 121), (52, 121)]
        };
        let c = if v.m.live { v.glow(v.m.side as usize & 1, t.dim) } else { t.dim };
        for (k, (x, y)) in PATH.into_iter().enumerate() {
            let on = v.m.level as i32 * 7 > k as i32 * LEVELS;
            disc(lcd, x, y, 2 + k as i32 / 3, if on { c } else { t.card_hi });
        }
    }
    if v.has(STATUS) {
        if TALL { small(lcd, (34, 104), (72, 104)) } else { small(lcd, (145, 13), (145, 40)) }
    }
}
