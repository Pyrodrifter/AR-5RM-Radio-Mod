// Comic: pop art, with the name in a burst.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = false;

/// The burst's middle and size, and the box below it.
const BURST: (i32, i32, i32, i32) = if TALL { (64, 60, 62, 46) } else { (80, 48, 78, 33) };
const BOX: i32 = if TALL { 105 } else { 83 };
/// A quarter of its points, every ten degrees, a long one first.
const POINTS: [(i8, i8); 10] = [(100, 0), (77, 14), (94, 34), (68, 39), (77, 64), (50, 60), (50, 87), (27, 73), (17, 98), (0, 78)];

/// Dotted paper with the burst on it, its edge in ink.
fn ground(x: i32, y: i32, bg: Rgb565) -> Rgb565 {
    let t = theme::t();
    // The scan screen's frequency is on a plain card.
    if bg == t.card || !(14..BOX).contains(&y) {
        return bg;
    }
    let (cx, cy, rx, ry) = BURST;
    let (u, w) = ((x - cx).abs() * 256 / rx, (y - cy).abs() * 256 / ry);
    let at = |k: usize| (POINTS[k].0 as i32, POINTS[k].1 as i32);
    let k = (0..8).find(|&k| u * at(k + 1).1 >= w * at(k + 1).0).unwrap_or(8);
    let (a, b) = (at(k), at(k + 1));
    // How far out this is between the middle and the edge, which is at about 3460.
    let far = u * (b.1 - a.1) - w * (b.0 - a.0);
    if far < 3240 {
        t.card
    } else if far < 3460 {
        t.text
    } else if y % 6 < 2 && (x + y / 6 % 2 * 3) % 6 < 2 {
        t.line
    } else {
        t.bg
    }
}

/// Ink around the letters.
fn rim() -> Rgb565 {
    theme::t().text
}

/// A white box with an edge of ink.
fn caption(lcd: &mut impl Lcd, x: i32, w: i32) {
    fill(lcd, x, 0, w, 14, theme::t().text);
    fill(lcd, x + 1, 1, w - 2, 12, theme::t().card_hi);
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    let (cx, cy, _, _) = BURST;
    let mid = if TALL { 45 } else { 58 };
    if v.has(BASE) {
        back(lcd, 0, 0, W, H, t.bg);
        for (x, w) in [(0, 43), (mid, 46), (W - 32, 32)] {
            caption(lcd, x, w);
        }
        round(lcd, 2, BOX - 1, W - 4, H - BOX - 17, t.text);
        round(lcd, 3, BOX, W - 6, H - BOX - 19, t.card_hi);
        fill(lcd, 0, H - 17, W, 1, t.text);
        fill(lcd, 0, H - 16, W, 16, t.card);
    }
    if v.has(STATUS) {
        cell(lcd, tag(&v.snap, i).as_str(), 4, 2, 36, Left, (t.text, t.card_hi));
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), mid + 2, 2, 42, Mid, (if v.snap.is_transmitting { c } else { t.text }, t.card_hi));
        let (s, c) = volts(app, t.text);
        cell(lcd, s.as_str(), W - 28, 2, 24, Right, (c, t.card_hi));
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        let (w, h) = if TALL { (92, 56) } else { (112, 44) };
        let c = if typing(&v.snap) { t.warn } else { t.accent };
        name(lcd, lines(s.as_str(), 5, w - 20), (cx - w / 2, cy - h / 2, w, h), 22, 4, Mid, (c, t.bg));
        cell(lcd, mhz(side.hz, 5).as_str(), 7, BOX + 2, 54, Left, (t.text, t.card_hi));
        let (x, y) = if TALL { (7, BOX + 12) } else { (W - 86, BOX + 2) };
        cell(lcd, details(side).as_str(), x, y, 78, if TALL { Left } else { Right }, (t.dim, t.card_hi));
    }
    if v.has(METER) {
        let (x, y) = if TALL { (W - 38, BOX + 2) } else { (W - 38, BOX + 13) };
        cell(lcd, reading(&v.m).as_str(), x, y, 30, Right, (t.text, t.card_hi));
        let y = BOX + if TALL { 24 } else { 14 };
        let lit = v.m.level as i32 * 10 / LEVELS;
        let c = if v.m.tx { t.alert } else if v.m.live { t.accent } else { t.dim };
        for k in 0..10 {
            fill(lcd, 8 + k * 11, y, 9, 8, t.text);
            fill(lcd, 9 + k * 11, y + 1, 7, 6, if k < lit { c } else { t.card_hi });
        }
    }
    other(lcd, app, v, 5, H - 15, W - 10, t.card);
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
