// Stencil: a field crate. The name is sprayed across it, the other side is a placard on its
// corner like the ones for dangerous goods, and the signal is the hazard tape along the bottom.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

/// The bridges that hold the inside of a stencil's letters.
fn cut(ch: u8, px: i32, w: i32) -> bool {
    w > 9 && b"0235689ABCDEFGOPQRSU".contains(&ch.to_ascii_uppercase()) && (px == w / 2 || px == w / 2 - 1)
}

/// The placard: a square on its corner with a rim. What is beside it in its box is painted too.
fn placard(lcd: &mut impl Lcd, cx: i32, cy: i32, r: i32, rim: Rgb565, inside: Rgb565) {
    for y in -r..=r {
        let (w, bg) = (r - y.abs(), theme::t().bg);
        fill(lcd, cx - r, cy + y, r - w, 1, bg);
        fill(lcd, cx + w + 1, cy + y, r - w, 1, bg);
        fill(lcd, cx - w, cy + y, 2 * w + 1, 1, rim);
        if w > 3 {
            fill(lcd, cx - w + 3, cy + y, 2 * w - 5, 1, inside);
        }
    }
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    let side = &v.snap.sides[i];
    // The name's place, the frequency's, the placard, and the tape.
    let (area, hz, (cx, cy, r), tape) = if TALL {
        ((7, 17, W - 14, 54), (7, 78, W - 14, 18), (W - 32, 127, 30), H - 1)
    } else {
        ((6, 16, W - 12, 32), (6, 84, 92, 18), (W - 30, 80, 29), H - 1)
    };
    let tape_h = if TALL { 0 } else { 15 };
    if v.has(BASE) {
        for y in if TALL { [13, 74, 103] } else { [13, 50, 0] } {
            fill(lcd, 0, y, W, 1, t.card);
            fill(lcd, 0, y + 1, W, 1, t.card_hi);
        }
        // This side up.
        let (x, y) = if TALL { (8, 128) } else { (6, 57) };
        for x in [x, x + 11] {
            for k in 0..5 {
                fill(lcd, x + 4 - k, y + k, 2 * k + 1, 1, t.dim);
            }
            fill(lcd, x + 3, y + 5, 3, 7, t.dim);
        }
        fill(lcd, x, y + 14, 20, 2, t.dim);
        if !TALL {
            text(lcd, "THIS", 30, 57, t.dim);
            text(lcd, "SIDE UP", 30, 66, t.dim);
        } else {
            text(lcd, "SIDE UP", 7, 146, t.dim);
        }
    }
    if v.has(STATUS) {
        cell(lcd, tag(&v.snap, i).as_str(), 6, 2, 30, Left, (t.text, t.bg));
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), 42, 2, 42, Left, (c, t.bg));
        let (s, c) = volts(app, t.dim);
        cell(lcd, s.as_str(), W - 30, 2, 24, Right, (c, t.bg));
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        name(lcd, lines(s.as_str(), if TALL { 6 } else { 12 }, area.2), area, 24, 5, Left, (ink(&v.snap), t.bg));
        let sub = if s == mhz(side.hz, 3) { mhz(side.hz, 5) } else { mhz(side.hz, 3) };
        big(lcd, sub.as_str(), hz.0, hz.1, hz.2, 15, hz.3, 3, Left, (t.accent, t.bg));
        // Stamped below it.
        let (y, tone) = (if TALL { 108 } else { 103 }, tone_text(side));
        if TALL {
            cell(lcd, power(side), 7, y, 24, Left, (t.text, t.bg));
            cell(lcd, shift(side), 33, y, 18, Left, (t.text, t.bg));
            cell(lcd, tone.as_str(), 7, y + 10, 36, Left, (t.text, t.bg));
        } else {
            cell(lcd, power(side), 77, 57, 24, Left, (t.text, t.bg));
            cell(lcd, shift(side), 77, 67, 18, Left, (t.text, t.bg));
            cell(lcd, tone.as_str(), 6, 103, 36, Left, (t.text, t.bg));
        }
    }
    if v.has(TITLE | LIVE) {
        let c = v.glow(o, if v.dual() { t.accent } else { t.dim });
        // Filled with dual watch on, an outline without.
        let full = v.dual() || v.heard_on(o);
        let (inside, ink, edge) = if full { (c, t.bg, t.text) } else { (t.bg, t.text, t.dim) };
        placard(lcd, cx, cy, r, edge, inside);
        let s = title(app, &v.snap, o);
        // The panel across it, where the real ones have a number.
        let [a, b] = lines(s.as_str(), 8, 56);
        let (y, h) = if b.is_empty() { (cy - 3, 14) } else { (cy - 4, 23) };
        big(lcd, SIDES[o], cx - 7, y - 16, 15, 15, 14, 4, Mid, (ink, inside));
        fill(lcd, cx - 28, y, 57, h, edge);
        fill(lcd, cx - 27, y + 1, 55, h - 2, t.bg);
        cell(lcd, a, cx - 24, y + 2, 49, Mid, (t.text, t.bg));
        if !b.is_empty() {
            cell(lcd, b, cx - 24, y + 11, 49, Mid, (t.text, t.bg));
        }
    }
    if v.has(METER | LIVE) {
        let lit = if v.m.tx { t.alert } else if v.m.live { t.accent } else { t.dim };
        if TALL {
            // Up the edge between the stamps and the placard: a column of bars.
            for k in 0..LEVELS {
                fill(lcd, 52, 151 - k * 3, 8, 2, if k < v.m.level as i32 { lit } else { t.card });
            }
        } else {
            let n = 16;
            for k in 0..n {
                for r in 0..tape_h - 3 {
                    fill(lcd, 5 + k * 10 - r / 2, tape - tape_h + 4 + r, 5, 1, if k * LEVELS < v.m.level as i32 * n { lit } else { t.card });
                }
            }
        }
        if !TALL {
            cell(lcd, reading(&v.m).as_str(), 48, 103, 36, Left, (t.accent, t.bg));
        }
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 15), top: 18, row: 14, gap: 1, left: 14, right: 12, foot: 0, big: false, wheel: false, round: false, edge: (2, 2, 2, 2) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    fill(lcd, 0, 15, W, 1, t.card);
    fill(lcd, 0, 16, W, 1, t.card_hi);
    (t.text, t.accent, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    if away == Some(0) {
        for r in 0..13 {
            // Slanted, like its meter, and with a stripe at the front.
            fill(lcd, 10 - r / 2, y + r, W - 14, 1, t.accent);
            fill(lcd, 7 - r / 2, y + r, 2, 1, t.accent);
        }
        (t.bg, t.bg, t.accent)
    } else {
        (t.text, t.dim, t.bg)
    }
}
