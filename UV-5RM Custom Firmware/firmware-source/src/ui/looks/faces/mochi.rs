// Mochi: a cat that dozes until somebody calls, with a kitten for the other side. What they say
// is in their speech bubbles, the signal in hearts, and the battery is what fish is left. With
// dual watch on there are two cats.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

const HEART: [u8; 6] = [54, 127, 127, 62, 28, 8];
const FISH: [u8; 5] = [0b0011101, 0b1111111, 0b1011110, 0b1111111, 0b0011101];

/// Bits of a small picture, the leftmost pixel in the highest of `w`.
fn stamp(lcd: &mut impl Lcd, x: i32, y: i32, w: i32, rows: &[u8], color: Rgb565) {
    for (r, bits) in rows.iter().enumerate() {
        for k in 0..w {
            if bits >> (w - 1 - k) & 1 != 0 {
                fill(lcd, x + k, y + r as i32, 1, 1, color);
            }
        }
    }
}

/// A side's cat, 64 by 48, or half that size.
fn cat(lcd: &mut impl Lcd, x: i32, y: i32, v: &View, i: usize, small: bool) {
    let t = theme::t();
    // The two have another fur.
    let fur = if i == 0 { t.card } else { t.card_hi };
    let colors = [t.bg, fur, t.text, t.accent];
    let k = 1 + small as usize;
    let pixels = (0..48 / k).flat_map(|y| (0..64 / k).map(move |x| (x * k, y * k))).map(|(x, y)| {
        let at = y * 32 + if x < 32 { x } else { 63 - x };
        colors[(CAT[at / 4] >> (at % 4 * 2) & 3) as usize]
    });
    lcd.fill_contiguous(&Rectangle::new(Point::new(x, y), Size::new(64 / k as u32, 48 / k as u32)), pixels).ok();
    let (talks, hears) = (v.m.tx && v.main() == i, v.heard_on(i));
    if small {
        for e in [9, 21] {
            if talks || hears {
                fill(lcd, x + e, y + 12, 2, 4, t.text);
            } else {
                fill(lcd, x + e - 1, y + 14, 4, 1, t.text);
            }
        }
        fill(lcd, x + 15, y + 17, 2, if hears { 3 } else { 1 }, t.accent);
        return;
    }
    for e in [16, 41] {
        if talks || hears {
            // Wide awake, with a glint.
            stamp(lcd, x + e, y + 22, 7, &[28, 62, 127, 127, 127, 127, 127, 62, 28], t.text);
            fill(lcd, x + e + 2, y + 24, 2, 2, fur);
        } else {
            stamp(lcd, x + e, y + 27, 7, &[65, 34, 28], t.text);
        }
        fill(lcd, x + if e < 32 { 9 } else { 49 }, y + 33, 6, 3, blend(fur, t.accent, 6));
    }
    fill(lcd, x + 31, y + 32, 2, 2, t.accent);
    if talks {
        stamp(lcd, x + 28, y + 35, 8, &[126, 255, 255, 255, 126, 60], t.accent);
    } else if hears {
        stamp(lcd, x + 30, y + 36, 4, &[6, 15, 15, 6], t.accent);
    } else {
        stamp(lcd, x + 28, y + 35, 8, &[153, 102], t.text);
    }
}

/// A speech bubble whose tip is `tip` from its left edge, under it.
fn bubble(lcd: &mut impl Lcd, x: i32, y: i32, w: i32, h: i32, tip: i32) {
    let t = theme::t();
    round(lcd, x, y, w, h, t.text);
    round(lcd, x + 1, y + 1, w - 2, h - 2, t.card);
    for k in 0..6 {
        fill(lcd, x + tip, y + h - 1 + k, 7 - k, 1, t.text);
        fill(lcd, x + tip + 1, y + h - 1 + k, 5 - k, 1, t.card);
    }
}

fn hearts(lcd: &mut impl Lcd, v: &View, i: usize, x: i32, y: i32, bg: Rgb565) {
    let t = theme::t();
    let n = (v.level(i) * 5 + LEVELS - 1) / LEVELS;
    for k in 0..5 {
        let c = if k >= n { if bg == t.card { t.card_hi } else { t.card } } else if v.m.live { t.accent } else { t.dim };
        stamp(lcd, x + k * 9, y, 7, &HEART, c);
    }
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    // Where the fish and the note are.
    let (fx, fy, nx, ny) = if v.dual() {
        if TALL { (W - 34, 76, 3, 74) } else { (W / 2 - 3, 80, W / 2 - 21, 66) }
    } else if TALL {
        (4, 149, 40, 147)
    } else {
        (W - 35, 77, W - 80, 75)
    };
    if v.has(STATUS) {
        let (_, c) = volts(app, t.dim);
        let bars = app.battery_bars() as i32;
        // In a row, or on top of each other between the two cats.
        let (dx, dy) = if v.dual() && !TALL { (0, 9) } else { (8, 0) };
        for k in 0..4 {
            stamp(lcd, fx + k * dx, fy + k * dy, 7, &FISH, if k < bars { c } else { t.card_hi });
        }
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), nx, ny, 42, if v.dual() { Mid } else { Left }, (c, t.bg));
    }
    if v.dual() {
        for k in 0..2 {
            let side = &v.snap.sides[k];
            // Side by side, or one above the other and mirrored.
            let (bx, by, bw, bh, cx, cy, tip) = if TALL {
                let y = k as i32 * 84;
                (3, y + 1, W - 6, 22, if k == 0 { 2 } else { 62 }, y + 26, if k == 0 { 30 } else { 90 })
            } else {
                (2 + k as i32 * 79, 2, 77, 60, 8 + k as i32 * 80, 76, 34)
            };
            if v.has(BASE) {
                bubble(lcd, bx, by, bw, bh, tip);
            }
            if v.has(LIVE) {
                cat(lcd, if TALL { cx } else if k == 0 { 0 } else { W - 64 }, if TALL { cy } else { cy }, v, k, false);
            }
            if v.has(TITLE) {
                let s = title(app, &v.snap, k);
                let c = (if k == i { ink(&v.snap) } else { t.text }, t.card);
                if TALL {
                    big(lcd, s.as_str(), bx + 5, by + 4, bw - 10, 14, 14, 3, Mid, c);
                    let x = if k == 0 { 72 } else { 4 };
                    let align = if k == 0 { Right } else { Left };
                    cell(lcd, under(v, k, &s).as_str(), x, cy + 4, 52, align, (t.text, t.bg));
                    cell(lcd, tone_text(side).as_str(), x, cy + 14, 52, align, (t.dim, t.bg));
                    cell(lcd, power(side), x, cy + 24, 52, align, (t.dim, t.bg));
                } else {
                    name(lcd, lines(s.as_str(), 6, bw - 10), (bx + 5, by + 4, bw - 10, 34), 14, 3, Mid, c);
                    cell(lcd, under(v, k, &s).as_str(), bx + 5, by + 40, bw - 10, Mid, (t.dim, t.card));
                }
            }
            if v.has(METER | LIVE) {
                if TALL {
                    hearts(lcd, v, k, if k == 0 { 80 } else { 5 }, cy + 38, t.bg);
                } else {
                    hearts(lcd, v, k, bx + 17, by + 52, t.card);
                }
            }
        }
        return;
    }
    let (side, off) = (&v.snap.sides[i], &v.snap.sides[o]);
    // The bubble over all of the width, the cat below it, and the kitten's place.
    let (bh, cy, kx, ky) = if TALL { (62, 70, 92, 134) } else { (62, 74, 124, 103) };
    if v.has(BASE) {
        bubble(lcd, 2, 2, W - 4, bh, 36);
        if TALL {
            bubble(lcd, 44, 121, W - 47, 14, 50);
        } else {
            bubble(lcd, 72, 88, W - 74, 14, 58);
        }
    }
    if v.has(LIVE) {
        cat(lcd, 3, cy, v, i, false);
        cat(lcd, kx, ky, v, o, true);
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        let w = W - 16;
        cell(lcd, tag(&v.snap, i).as_str(), 8, 6, 30, Left, (t.accent, t.card));
        cell(lcd, mhz(side.hz, 5).as_str(), W - 62, 6, 54, Right, (t.dim, t.card));
        name(lcd, lines(s.as_str(), if TALL { 9 } else { 12 }, w), (8, 18, w, 30), 18, 3, Mid, (ink(&v.snap), t.card));
        cell(lcd, details(side).as_str(), 54, 51, W - 62, Right, (t.dim, t.card));
    }
    if v.has(METER) {
        hearts(lcd, v, i, 9, 53, t.card);
    }
    if v.has(TITLE | LIVE) {
        let s = title(app, &v.snap, o);
        let (x, y, w) = if TALL { (47, 123, W - 53) } else { (75, 90, W - 80) };
        let c = v.glow(o, t.dim);
        cell(lcd, s.as_str(), x, y, w, Mid, (c, t.card));
        let (x, y) = if TALL { (74, 147) } else { (100, 112) };
        cell(lcd, SIDES[o], x, y, 12, Right, (t.accent, t.bg));
        let _ = off;
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 15), top: 16, row: 15, gap: 1, left: 19, right: 9, foot: 0, big: false, wheel: false, round: true, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    (t.text, t.accent, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    let c = match away {
        Some(0) => (t.bg, t.bg, t.accent),
        Some(_) => (t.text, t.dim, t.card),
        None => return (t.text, t.text, t.bg),
    };
    round(lcd, 3, y, W - 6, 14, c.2);
    stamp(lcd, 9, y + 4, 7, &HEART, if away == Some(0) { t.bg } else { t.card_hi });
    c
}
