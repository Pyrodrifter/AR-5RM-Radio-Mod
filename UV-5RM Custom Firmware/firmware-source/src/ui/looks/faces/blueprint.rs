// Blueprint: the drawing of an aerial cut for your channel, with its length written beside it,
// arcs from its tip for the signal, and in the corner the title block, which has the other side.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = false;

/// The paper's squares show through everything that is on it.
fn ground(x: i32, y: i32, bg: Rgb565) -> Rgb565 {
    let t = theme::t();
    if bg == t.bg && (x & 7 == 4 || y & 7 == 4) { t.card } else { bg }
}
#[inline(never)]
fn back(lcd: &mut impl Lcd, x: i32, y: i32, w: i32, h: i32, bg: Rgb565) {
    if w > 0 && h > 0 {
        let area = Rectangle::new(Point::new(x, y), Size::new(w as u32, h as u32));
        lcd.fill_contiguous(&area, area.points().map(|p| ground(p.x, p.y, bg))).ok();
    }
}

/// The aerial's middle, its tip, and where its radials start.
const MAST: (i32, i32, i32) = if TALL { (28, 26, 92) } else { (28, 26, 80) };

/// A quarter of the wavelength in millimetres.
fn quarter(hz: u32) -> Str {
    let mut s = Str::new();
    num(&mut s, 749_481 / (hz / 100_000).max(1), 1);
    s
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    let side = &v.snap.sides[i];
    let (cx, tip, foot) = MAST;
    // The column with the text, and the title block with the height of its rows.
    let (x, (bx, by, bw), row) = if TALL { (62, (2, 118, W - 4), 27) } else { (62, (62, 85, W - 64), 27) };
    if v.has(BASE) {
        back(lcd, 0, 0, W, H, t.bg);
        icons::draw_outline(lcd, Point::new(2, 2), Size::new(W as u32 - 4, H as u32 - 4), t.line);
        // The aerial: a rod, its radials, and the cable down to the ground.
        icons::draw_outline(lcd, Point::new(cx - 1, tip), Size::new(3, (foot - tip) as u32), t.text);
        icons::draw_outline(lcd, Point::new(cx - 3, foot), Size::new(7, 6), t.text);
        for k in 0..15 {
            for d in [-1, 1] {
                fill(lcd, cx + d * (4 + k), foot + 3 + k * 2 / 3, 1, 2, t.text);
            }
        }
        let ground = if TALL { 112 } else { 107 };
        fill(lcd, cx, foot + 6, 1, ground - foot - 6, t.dim);
        fill(lcd, 9, ground, 39, 1, t.line);
        for k in 0..8 {
            for q in 0..4 {
                fill(lcd, 12 + k * 5 - q, ground + 1 + q, 1, 1, t.line);
            }
        }
        // Its length, between two arrows.
        fill(lcd, cx + 3, tip, 19, 1, t.line);
        fill(lcd, cx + 7, foot, 15, 1, t.line);
        fill(lcd, cx + 18, tip, 1, foot - tip, t.line);
        for k in 1..6 {
            fill(lcd, cx + 18 - k / 2, tip + k, k / 2 * 2 + 1, 1, t.line);
            fill(lcd, cx + 18 - k / 2, foot - k, k / 2 * 2 + 1, 1, t.line);
        }
        // The title block's lines.
        icons::draw_outline(lcd, Point::new(bx, by), Size::new(bw as u32, (H - 2 - by) as u32), t.line);
        fill(lcd, bx, by + row, bw, 1, t.line);
        fill(lcd, bx + 13, by, 1, row, t.line);
        fill(lcd, bx + bw / 2, by + row, 1, H - 2 - by - row, t.line);
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        let w = W - 5 - x;
        name(lcd, lines(s.as_str(), 6, 72), (x, 17, w, if TALL { 40 } else { 36 }), 14, 2, Left, (ink(&v.snap), t.bg));
        let mut s = Str::new();
        s.write_str("FIG.").ok();
        s.write_str(tag(&v.snap, i).as_str()).ok();
        cell(lcd, s.as_str(), x, 5, 54, Left, (t.dim, t.bg));
        turned(lcd, quarter(side.hz).as_str(), cx + 14, (tip + foot) / 2 - if TALL { 13 } else { 7 }, 26, true, Mid, (t.accent, t.bg));
        let (y, by, tone) = (if TALL { 62 } else { 57 }, shift_by(side), tone_text(side));
        cell(lcd, mhz(side.hz, 5).as_str(), x, y, 60, Left, (t.accent, t.bg));
        if TALL {
            cell(lcd, power(side), x, y + 11, 24, Left, (t.text, t.bg));
            cell(lcd, mode(side), x + 34, y + 11, 24, Left, (t.text, t.bg));
            cell(lcd, by.as_str(), x, y + 21, 42, Left, (t.text, t.bg));
            cell(lcd, tone.as_str(), x, y + 31, 42, Left, (t.text, t.bg));
        } else {
            cell(lcd, power(side), W - 30, y, 24, Right, (t.text, t.bg));
            cell(lcd, by.as_str(), x, y + 12, 42, Left, (t.text, t.bg));
            cell(lcd, tone.as_str(), W - 42, y + 12, 36, Right, (t.text, t.bg));
        }
    }
    if v.has(TITLE | LIVE) {
        // The block's first field: filled when the other side is heard, drawn in full with dual watch on.
        let s = title(app, &v.snap, o);
        let c = v.glow(o, if v.dual() { t.text } else { t.dim });
        let on = v.heard_on(o);
        let bg = if on { c } else { t.card };
        fill(lcd, bx + 1, by + 1, 12, row - 1, bg);
        text(lcd, SIDES[o], bx + 5, by + row / 2 - 4, if on { t.bg } else { t.accent });
        let (nx, nw) = (bx + 17, bw - 20);
        back(lcd, bx + 14, by + 1, nw + 5, row - 1, t.bg);
        name(lcd, lines(s.as_str(), if TALL { 9 } else { 8 }, 999), (nx, by + 3, nw, row - 5), 10, 2, Left, (c, t.bg));
    }
    let y = by + row + 2;
    if v.has(STATUS) {
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), bx + 5, y, bw / 2 - 6, Left, (c, t.bg));
        let (s, c) = volts(app, t.text);
        cell(lcd, s.as_str(), bx + bw - 29, y, 24, Right, (c, t.bg));
    }
    if v.has(METER | LIVE) {
        // Waves off the tip of the rod: the stronger, the more.
        let c = v.glow(v.m.side as usize & 1, t.text);
        let on = if v.m.live { v.m.level as i32 * 4 + LEVELS - 1 } else { 0 } / LEVELS;
        for (x0, s) in [(cx - 23, -1), (cx + 4, 1)] {
            let area = Rectangle::new(Point::new(x0, tip - 18), Size::new(20, 37));
            let pixels = area.points().map(|p| {
                let (dx, dy) = ((p.x - cx) * s, p.y - tip);
                let d = dx * dx + dy * dy;
                // Four of them, five pixels apart, and only to the sides.
                let k = (1..5).find(|k| { let r = 3 + k * 5; d >= r * r - r && d < r * r + r });
                match k {
                    Some(k) if dy.abs() < dx + 1 => if k <= on { c } else { t.line },
                    _ if s == 1 && (dy == 0 && p.x < cx + 22 || p.x == cx + 18 && dy > 0) => t.line,
                    _ => ground(p.x, p.y, t.bg),
                }
            });
            lcd.fill_contiguous(&area, pixels).ok();
        }
        let (x, y) = if TALL { (x, 104) } else { (12, 113) };
        cell(lcd, reading(&v.m).as_str(), x, y, 36, Left, (t.accent, t.bg));
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 14), top: 17, row: 14, gap: 1, left: 12, right: 12, foot: 0, big: false, wheel: false, round: false, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(lcd: &mut impl Lcd) {
    back(lcd, 0, 0, W, H, theme::t().bg);
}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    back(lcd, 0, 0, W, 17, t.bg);
    fill(lcd, 2, 14, W - 4, 1, t.line);
    (t.text, t.dim, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    back(lcd, 0, y, W, 14, t.bg);
    if away == Some(0) {
        fill(lcd, 4, y, W - 8, 13, t.text);
        fill(lcd, 5, y + 1, W - 10, 11, t.card);
        (t.text, t.accent, t.card)
    } else {
        (t.text, t.dim, t.bg)
    }
}
