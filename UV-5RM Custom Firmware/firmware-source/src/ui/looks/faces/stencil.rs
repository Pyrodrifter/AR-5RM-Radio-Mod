// Stencil: paint sprayed on a field crate.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

/// The bridges that hold the inside of a stencil's letters.
fn cut(ch: u8, px: i32, w: i32) -> bool {
    w > 9 && b"0235689ABCDEFGOPQRSU".contains(&ch.to_ascii_uppercase()) && (px == w / 2 || px == w / 2 - 1)
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    let (name_h, hz, stripes) = if TALL { (56, 81, 103) } else { (31, 56, 79) };
    if v.has(BASE) {
        // Planks, a frame and its screws.
        for y in [18, stripes - 26, stripes + 26] {
            fill(lcd, 0, y, W, 1, t.card);
            fill(lcd, 0, y + 1, W, 1, t.card_hi);
        }
        icons::draw_outline(lcd, Point::new(2, 2), Size::new(W as u32 - 4, H as u32 - 4), t.card);
        for x in [5, W - 8] {
            for y in [5, H - 8] {
                fill(lcd, x, y, 3, 3, t.card);
                fill(lcd, x + 1, y + 1, 1, 1, t.line);
            }
        }
    }
    if v.has(STATUS) {
        cell(lcd, tag(&v.snap, i).as_str(), 12, 6, 30, Left, (t.text, t.bg));
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), 46, 6, 42, Left, (c, t.bg));
        let (s, c) = volts(app, t.accent);
        cell(lcd, s.as_str(), W - 36, 6, 24, Right, (c, t.bg));
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        name(lcd, lines(s.as_str(), if TALL { 6 } else { 12 }, W - 20), (10, 21, W - 20, name_h), 24, 5, Left, (ink(&v.snap), t.bg));
        // Under a frequency, all of it.
        let digits = if s.as_str() == mhz(side.hz, 3).as_str() { 5 } else { 3 };
        big(lcd, mhz(side.hz, digits).as_str(), 10, hz, W - 20, 16, 19, 3, Left, (t.accent, t.bg));
        cell(lcd, details(side).as_str(), 10, stripes + 13, if TALL { W - 20 } else { 96 }, Left, (t.text, t.bg));
    }
    if v.has(METER) {
        if !TALL {
            cell(lcd, reading(&v.m).as_str(), W - 52, stripes + 13, 42, Right, (t.accent, t.bg));
        }
        let lit = if v.m.tx { t.alert } else if v.m.live { t.accent } else { t.dim };
        let n = if TALL { 10 } else { LEVELS };
        for k in 0..n {
            for r in 0..9 {
                fill(lcd, 15 + k * 10 - r / 2, stripes + r, 5, 1, if k * LEVELS < v.m.level as i32 * n { lit } else { t.card });
            }
        }
    }
    other(lcd, app, v, 10, stripes + if TALL { 31 } else { 29 }, W - 20, t.bg);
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
