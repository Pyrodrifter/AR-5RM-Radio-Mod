// Comic: a page of panels. The channel has the first, the noise it makes the second, and
// meanwhile, in the third, there is the other side. With dual watch on both have a panel of
// the same size, and the noise is in the one where it happens.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = false;

/// Where the page is cut: the first panel's lower edge on the left, and the gap between the
/// other two at the top. Both cuts are slanted.
const CUT: (i32, i32) = if TALL { (92, 62) } else { (72, 80) };

/// The burst's middle and size.
const BURST: (i32, i32, i32, i32) = if TALL { (30, 124, 34, 30) } else { (40, 100, 44, 26) };
/// A quarter of its points, every ten degrees, a long one first.
const POINTS: [(i8, i8); 10] = [(100, 0), (77, 14), (94, 34), (68, 39), (77, 64), (50, 60), (50, 87), (27, 73), (17, 98), (0, 78)];

/// How far a place is into the first panel, the second or the third, and which it is.
fn panel_of(x: i32, y: i32, dual: bool) -> (usize, i32) {
    if dual {
        // Two of them, side by side or one above the other.
        let d = if TALL { y - 80 + (x - W / 2) / 10 } else { x - 80 + (y - H / 2) / 8 };
        return if d < 0 { (0, -d) } else { (2, d) };
    }
    let d = y - CUT.0 + (x - W / 2) / 16;
    if d < 0 {
        return (0, -d);
    }
    let e = x - CUT.1 + (y - CUT.0) / 6;
    if e < 0 { (1, d.min(-e)) } else { (2, d.min(e)) }
}

/// Dotted paper in the first panel, a burst in the second, plain in the third; ink and a white
/// gap between them.
fn paint(x: i32, y: i32, dual: bool) -> Rgb565 {
    let t = theme::t();
    let (n, far) = panel_of(x, y, dual);
    if far < 2 {
        return t.card_hi;
    }
    if far < 4 {
        return t.text;
    }
    let dot = y % 6 < 2 && (x + y / 6 % 2 * 3) % 6 < 2;
    match n {
        0 => if dot { t.line } else { t.bg },
        2 => if dual && dot { t.card_hi } else { t.card },
        _ => {
            let (cx, cy, rx, ry) = BURST;
            let (u, w) = ((x - cx).abs() * 256 / rx, (y - cy).abs() * 256 / ry);
            let at = |k: usize| (POINTS[k].0 as i32, POINTS[k].1 as i32);
            let k = (0..8).find(|&k| u * at(k + 1).1 >= w * at(k + 1).0).unwrap_or(8);
            let (a, b) = (at(k), at(k + 1));
            // How far out this is between the middle and the edge, which is at about 3460.
            let far = u * (b.1 - a.1) - w * (b.0 - a.0);
            if far < 3100 { t.card } else if far < 3460 { t.text } else { t.accent }
        }
    }
}

/// What is behind the letters: the page, or the plain colour they ask for. The accent asks for
/// the page with dual watch on.
fn ground(x: i32, y: i32, bg: Rgb565) -> Rgb565 {
    let t = theme::t();
    if bg == t.bg { paint(x, y, false) } else if bg == t.accent { paint(x, y, true) } else { bg }
}

/// Ink around the letters.
fn rim() -> Rgb565 {
    theme::t().text
}

/// A white box with an edge of ink at the top.
fn caption(lcd: &mut impl Lcd, x: i32, w: i32) {
    fill(lcd, x, 0, w, 14, theme::t().text);
    fill(lcd, x + 1, 1, w - 2, 12, theme::t().card_hi);
}

/// The same with something in it.
#[inline(never)]
fn says(lcd: &mut impl Lcd, x: i32, y: i32, s: &str, wide: i32, c: Rgb565) {
    let t = theme::t();
    fill(lcd, x, y, wide, 13, t.text);
    fill(lcd, x + 1, y + 1, wide - 2, 11, t.card_hi);
    cell(lcd, s, x + 3, y + 2, wide - 5, Mid, (c, t.card_hi));
}

/// The noise a signal makes.
fn shape(m: &MeterState) -> &'static str {
    if m.tx {
        return "BLAH!";
    }
    match m.level {
        _ if !m.live => "ZZZ",
        0..=3 => "PSST",
        4..=6 => "BZZT",
        7..=9 => "KRAK!",
        _ => "BOOM!",
    }
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    let page = if v.dual() { t.accent } else { t.bg };
    let (what, sc) = state(app, &v.snap);
    let (volt, vc) = volts(app, t.text);
    let sc = if urgent(&v.snap) { sc } else { t.text };
    let hue = |k: usize| if k == i && typing(&v.snap) { t.warn } else { t.accent };
    if v.has(BASE) {
        back(lcd, 0, 0, W, H, page);
    }
    if v.dual() {
        for k in 0..2 {
            let side = &v.snap.sides[k];
            let (x, y, w, h) = if TALL { (6, k as i32 * 84, W - 12, 34) } else { ([3, 88][k], 0, 70, 48) };
            if v.has(TITLE) {
                let s = title(app, &v.snap, k);
                name(lcd, lines(s.as_str(), if TALL { 12 } else { 6 }, 999), (x, y + 17, w, h), if TALL { 16 } else { 13 }, 3, Mid, (hue(k), page));
                says(lcd, if TALL { 3 } else { [0, 91][k] }, y + 1, tag(&v.snap, k).as_str(), 35, t.text);
                let mut more = under(v, k, &s);
                more.write_str(" ").ok();
                more.write_str(shift(side)).ok();
                let x = if TALL { x + 40 } else { x + 10 * k as i32 };
                says(lcd, x, if TALL { y + 1 } else { 68 }, more.as_str(), if TALL { 59 } else { 58 }, t.text);
            }
            if v.has(DISC | LIVE) {
                // Loud where somebody is heard, asleep in the other.
                let on = v.m.live && v.m.side as usize == k;
                let s = if on { shape(&v.m) } else { "ZZZ" };
                let (y, h) = if TALL { (y + 54, 19) } else { (86, 24) };
                let (x, w) = if TALL { (x + 2, 74) } else { (x + 2, 66) };
                big(lcd, s, x, y, w, 12, h, 3, Mid, (if on { t.card_hi } else { t.dim }, page));
            }
        }
        if v.has(STATUS) {
            let (a, b) = if TALL { ((W - 47, 59), (W - 31, 146)) } else { ((2, 114), (W - 31, 114)) };
            says(lcd, a.0, a.1, what.as_str(), 46, sc);
            says(lcd, b.0, b.1, volt.as_str(), 30, vc);
        }
        return;
    }
    let side = &v.snap.sides[i];
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        let two = if TALL { 6 } else { 12 };
        let area = if TALL { (3, 17, W - 6, 54) } else { (3, 16, W - 6, 34) };
        name(lcd, lines(s.as_str(), two, 999), area, 20, 4, Mid, (hue(i), page));
        says(lcd, 0, 0, tag(&v.snap, i).as_str(), 35, t.text);
        // What the narrator says.
        let mut more = under(v, i, &s);
        let d = details(side);
        let d = d.as_str();
        let d = if TALL { d.split_once(' ').map_or(d, |(_, b)| b) } else { d };
        more.write_str(" ").ok();
        more.write_str(&d[..d.len().min(23 - more.as_str().len())]).ok();
        says(lcd, if TALL { 3 } else { 6 }, if TALL { 73 } else { 53 }, more.as_str(), if TALL { 107 } else { 125 }, t.text);
    }
    if v.has(STATUS) {
        says(lcd, 38, 0, what.as_str(), 47, sc);
        says(lcd, W - 30, 0, volt.as_str(), 30, vc);
    }
    if v.has(DISC | LIVE) {
        let (cx, cy, rx, _) = BURST;
        let w = rx * 2 - 24;
        big(lcd, shape(&v.m), cx - w / 2, cy - 9, w, 11, 18, 2, Mid, (if v.m.live { t.accent } else { t.dim }, page));
    }
    if v.has(DISC | METER | LIVE) {
        // Over the burst's corner.
        says(lcd, 0, H - 13, reading(&v.m).as_str(), 35, t.text);
    }
    if v.has(TITLE | LIVE) {
        let s = title(app, &v.snap, o);
        let (x, y) = if TALL { (62, 101) } else { (84, 80) };
        says(lcd, x + 4, y, "MEANWHILE", 59, t.text);
        name(lcd, lines(s.as_str(), 6, 999), (x + 3, y + 16, W - x - 4, if TALL { 40 } else { 32 }), 11, 2, Mid, (v.glow(o, t.text), t.card));
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 14), top: 18, row: 15, gap: 1, left: 10, right: 10, foot: 0, big: false, wheel: false, round: false, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 14, W, 4, t.bg);
    caption(lcd, 0, W);
    (t.text, t.accent, t.card_hi)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    if away.is_none() {
        return (t.text, t.text, t.bg);
    }
    let c = if away == Some(0) { t.card } else { t.card_hi };
    // The selected one's edge is thick at both ends.
    let edge = if away == Some(0) { 3 } else { 0 };
    fill(lcd, 3 - edge, y, W - 6 + 2 * edge, 14, t.text);
    fill(lcd, 4, y + 1, W - 8, 12, c);
    (if away == Some(0) { t.accent } else { t.text }, t.text, c)
}
