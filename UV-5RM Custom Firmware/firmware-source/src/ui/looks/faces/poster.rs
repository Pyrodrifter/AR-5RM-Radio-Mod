// Poster: one huge number in front of a circle that grows with the signal.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

/// The number's strip is this high, from the fourth row on.
const TALLEST: i32 = if TALL { 84 } else { 72 };

fn radius(m: &MeterState) -> i32 {
    20 + if m.live { (m.level as i32 + 1) / 3 * if TALL { 5 } else { 4 } } else { 0 }
}

/// What is behind the number: the circle, or the paper.
fn behind(x: i32, y: i32, r: i32, c: Rgb565) -> Rgb565 {
    let (dx, dy) = if TALL { (x - 84, y - 46) } else { (x - 112, y - 40) };
    if dx * dx + dy * dy <= r * r + r { c } else { theme::t().bg }
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    // The rule, and the rows below it.
    let (rule, info) = if TALL { (92, 119) } else { (79, 100) };
    if v.has(BASE) {
        fill(lcd, 5, rule, W - 10, 3, t.text);
    }
    if v.has(TITLE | LIVE | DISC) {
        let (r, c) = (radius(&v.m), if v.m.tx { t.alert } else { t.accent });
        let s = number(side);
        // Two digits are enough for the first 99 channels.
        let s = s.as_str().strip_prefix("0").unwrap_or(s.as_str());
        let two = s.len() == 2;
        let (w, gap) = if TALL { (if two { 52 } else { 35 }, 6) } else { (if two { 56 } else { 45 }, 7) };
        let mut strip = |lcd: &mut _, x: i32, w: i32| {
            let area = Rectangle::new(Point::new(x, 4), Size::new(w as u32, TALLEST as u32));
            paper(lcd, area, r, c);
        };
        strip(lcd, 0, 5);
        for (k, ch) in s.bytes().enumerate() {
            let x = 5 + k as i32 * (w + gap);
            let thick = if two { 11 } else { 8 };
            // With a rim of paper, as the circle can have the number's own colour.
            let rim = (thick + 4) * (thick + 4) * 64;
            glyph(lcd, ch, x, 4, w, TALLEST, thick + 4, |far, px, py| {
                if far < rim { blend(t.bg, t.text, edge(far.min((thick + 1) * (thick + 1) * 64), thick)) } else { behind(x + px, 4 + py, r, c) }
            });
            let end = x + w;
            strip(lcd, end, if k + 1 == s.len() { W - end } else { gap });
        }
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        big(lcd, s.as_str(), 5, rule + if TALL { 7 } else { 6 }, W - if TALL { 10 } else { 42 }, 13, if TALL { 16 } else { 13 }, 3, Left, (ink(&v.snap), t.bg));
        if TALL {
            cell(lcd, details(side).as_str(), 5, info + 11, W - 42, Left, (t.text, t.bg));
        } else {
            cell(lcd, power(side), W - 29, rule + 8, 24, Right, (t.text, t.bg));
        }
        let mut s = Str::new();
        s.write_str(SIDES[i]).ok();
        s.write_str(" ").ok();
        s.write_str(mhz(side.hz, 5).as_str()).ok();
        cell(lcd, s.as_str(), 5, info, 66, Left, (t.accent, t.bg));
    }
    if v.has(STATUS) {
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), W - if TALL { 53 } else { 84 }, info, 48, if TALL { Right } else { Left }, (c, t.bg));
        let (s, c) = volts(app, t.dim);
        cell(lcd, s.as_str(), W - 35, info + if TALL { 11 } else { 0 }, 30, Right, (c, t.bg));
    }
    other(lcd, app, v, 5, H - 16, W - 10, t.bg);
}

#[inline(never)]
fn paper(lcd: &mut impl Lcd, area: Rectangle, r: i32, c: Rgb565) {
    lcd.fill_contiguous(&area, area.points().map(|p| behind(p.x, p.y, r, c))).ok();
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
