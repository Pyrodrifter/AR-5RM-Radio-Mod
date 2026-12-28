// Poster: one huge number in front of a circle that grows with the signal, and the other side
// printed up the edge of the sheet. With dual watch on it is a sheet in two halves, one with
// its colours swapped, and the circle is on the fold.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

/// How wide the band on the edge is.
const BAND: i32 = 15;

/// The circle's radius. Few sizes, as with each the number is drawn again.
fn shape(m: &MeterState) -> i32 {
    20 + if m.live { (m.level as i32 + 2) / 5 * if TALL { 7 } else { 5 } } else { 0 }
}

fn paper(lcd: &mut impl Lcd, (x, y, w, h): (i32, i32, i32, i32), behind: &impl Fn(i32, i32) -> Rgb565) {
    if w > 0 {
        let area = Rectangle::new(Point::new(x, y), Size::new(w as u32, h as u32));
        lcd.fill_contiguous(&area, area.points().map(|p| behind(p.x, p.y))).ok();
    }
}

/// A number as high as its box in front of a circle, with a rim of paper as the circle can
/// have the number's own colour.
#[inline(never)]
fn huge(lcd: &mut impl Lcd, s: &str, (x, y, w, h): (i32, i32, i32, i32), (cx, cy, r, c): (i32, i32, i32, Rgb565), (ink, bg): (Rgb565, Rgb565)) {
    // Two digits are enough for the first 99 channels.
    let s = s.strip_prefix("0").unwrap_or(s);
    let n = s.len() as i32;
    let gap = if w > 90 { 6 } else { 4 };
    let wide = (w - 8 - gap * (n - 1)) / n;
    let thick = (wide / 5).max(4).min(11);
    let behind = |x: i32, y: i32| if (x - cx) * (x - cx) + (y - cy) * (y - cy) <= r * r + r { c } else { bg };
    let mut paper = |lcd: &mut _, x: i32, w: i32| paper(lcd, (x, y, w, h), &behind);
    paper(lcd, x, 4);
    let rim = (thick + 4) * (thick + 4) * 64;
    let mut at = x + 4;
    for ch in s.bytes() {
        glyph(lcd, ch, at, y, wide, h, thick + 4, |far, px, py| {
            if far < rim { blend(bg, ink, edge(far.min((thick + 1) * (thick + 1) * 64), thick)) } else { behind(at + px, y + py) }
        });
        at += wide;
        paper(lcd, at, gap.min(x + w - at));
        at += gap;
    }
    paper(lcd, at, x + w - at);
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    let (what, sc) = state(app, &v.snap);
    let round = |v: &View| (shape(&v.m), if v.m.tx { t.alert } else { t.accent });
    if v.dual() {
        for k in 0..2 {
            let side = &v.snap.sides[k];
            // The second half has its colours swapped.
            let (ink_, bg) = if k == 0 { (t.text, t.bg) } else { (t.bg, t.text) };
            let (x, y, w, h) = if TALL { (0, k as i32 * 80, W, 80) } else { (k as i32 * 80, 0, 80, H) };
            if v.has(BASE) {
                fill(lcd, x, y, w, h, bg);
            }
            if v.has(TITLE | LIVE | DISC) {
                let (r, mut c) = round(v);
                if TALL && v.m.side as usize != k {
                    c = t.accent;
                }
                // On the fold, or on a tall sheet behind the number that is heard.
                let (spot, area) = if TALL {
                    let r = if v.m.side as usize == k { r / 2 + 2 } else { 13 };
                    ((38, y + 28, r, c), (0, y + 2, 76, 53))
                } else {
                    ((80, 38, r, c), (x, 2, 80, 72))
                };
                huge(lcd, number(side).as_str(), area, spot, (ink_, bg));
            }
            if v.has(TITLE | LIVE) {
                let s = title(app, &v.snap, k);
                let c = if k == i && typing(&v.snap) { t.accent } else { ink_ };
                let hz = under(v, k, &s);
                let (fx, fy) = if TALL { (80, y + 45) } else { (x + 5, 106) };
                if TALL {
                    big(lcd, s.as_str(), 5, y + 60, W - 10, 13, 15, 3, Left, (c, bg));
                    cell(lcd, power(side), 80, y + 25, 24, Left, (ink_, bg));
                    cell(lcd, shift(side), 107, y + 25, 18, Left, (ink_, bg));
                    cell(lcd, tone_text(side).as_str(), 80, y + 35, 36, Left, (ink_, bg));
                } else {
                    name(lcd, lines(s.as_str(), 6, 70), (x + 5, 77, 72, 27), 11, 2, Left, (c, bg));
                }
                cell(lcd, hz.as_str(), fx, fy, 42, Left, (ink_, bg));
                // The side: in a disc, filled where you would talk.
                let (dx, dy, on) = if TALL { (117, y + 12, k == i) } else { (x + 68, 115, k == i) };
                let c = if v.m.tx { t.alert } else { t.accent };
                disc(lcd, dx, dy, 8, if on { c } else { bg });
                text(lcd, SIDES[k], dx - 2, dy - 4, if on { bg } else { ink_ });
            }
        }
        if v.has(STATUS) {
            let on = urgent(&v.snap);
            let s = if on { what.as_str() } else { "" };
            let (volt, vc) = volts(app, if TALL { t.text } else { t.bg });
            if TALL {
                cell(lcd, volt.as_str(), 80, 7, 24, Left, (vc, t.bg));
                cell(lcd, s, 80, 87, 28, Left, (t.bg, if on { sc } else { t.text }));
            } else {
                cell(lcd, volt.as_str(), 85, 117, 24, Left, (vc, t.text));
                cell(lcd, s, 5, 117, 42, Left, (sc, t.bg));
            }
        }
        return;
    }
    let side = &v.snap.sides[i];
    let w = W - BAND;
    let (high, y) = if TALL { (86, 93) } else { (76, 82) };
    if v.has(TITLE | LIVE | DISC) {
        let (r, c) = round(v);
        let (cx, cy) = if TALL { (76, 48) } else { (100, 42) };
        huge(lcd, number(side).as_str(), (0, 0, w, high), (cx, cy, r, c), (t.text, t.bg));
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        let c = (if typing(&v.snap) { t.accent } else { t.text }, t.bg);
        if TALL {
            name(lcd, lines(s.as_str(), 8, w - 8), (5, y, w - 8, 35), 14, 3, Left, c);
        } else {
            big(lcd, s.as_str(), 5, y, w - 8, 13, 17, 3, Left, c);
        }
        let y = if TALL { 134 } else { 104 };
        cell(lcd, mhz(side.hz, 5).as_str(), 5, y, 54, Left, (t.accent, t.bg));
        cell(lcd, SIDES[i], w - 10, y, 6, Right, (t.text, t.bg));
        cell(lcd, details(side).as_str(), 5, y + 11, if TALL { w - 8 } else { 90 }, Left, (t.text, t.bg));
    }
    if v.has(STATUS) {
        let y = if TALL { 134 } else { 115 };
        cell(lcd, what.as_str(), if TALL { 62 } else { 100 }, y, if TALL { 38 } else { 42 }, Right, (sc, t.bg));
    }
    // The band.
    let c = v.glow(o, t.text);
    if v.has(BASE | LIVE) {
        fill(lcd, w, 0, BAND, H, c);
    }
    if v.has(TITLE | LIVE) {
        let mut s = Str::new();
        s.write_str(SIDES[o]).ok();
        s.write_str("  ").ok();
        s.write_str(title(app, &v.snap, o).as_str()).ok();
        turned(lcd, s.as_str(), w + 3, H - 96, 92, true, Left, (t.bg, c));
    }
    if v.has(STATUS | LIVE) {
        let (s, vc) = volts(app, t.bg);
        turned(lcd, s.as_str(), w + 3, 4, 24, true, Right, (vc, c));
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 15), top: 20, row: 14, gap: 0, left: 18, right: 7, foot: 0, big: false, wheel: false, round: false, edge: (0, 3, 0, 0) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    fill(lcd, 5, 15, W - 10, 3, t.text);
    (t.text, t.accent, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    let c = if away == Some(0) { (t.bg, t.bg, t.text) } else { (t.text, t.dim, t.bg) };
    fill(lcd, 0, y, W, MENU.row, c.2);
    if away == Some(0) {
        round(lcd, 5, y + 3, 8, 8, t.accent);
    }
    c
}
