// Blueprint: a technical drawing of your channel on squared paper, with the signal as a wave.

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

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    // The dimension line, the wave's middle, how high and long it is, and the table.
    let (size, mid, high, long, table) = if TALL { (80, 100, 12, 110, 126) } else { (52, 77, 12, 100, 93) };
    let columns = if TALL { [2, 34, 80] } else { [2, 44, 100] };
    if v.has(BASE) {
        back(lcd, 0, 0, W, H, t.bg);
        icons::draw_outline(lcd, Point::new(2, 2), Size::new(W as u32 - 4, H as u32 - 4), t.line);
        for y in [table, table + 14] {
            fill(lcd, 2, y, W - 4, 1, t.line);
        }
        for x in &columns[1..] {
            fill(lcd, *x, table, 1, 14, t.line);
        }
    }
    if v.has(STATUS) {
        let mut s = Str::new();
        if !TALL {
            s.write_str("FIG. ").ok();
        }
        s.write_str(SIDES[i]).ok();
        s.write_str("-").ok();
        s.write_str(number(side).as_str()).ok();
        cell(lcd, s.as_str(), 7, 6, if TALL { 30 } else { 60 }, Left, (t.dim, t.bg));
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), if TALL { 43 } else { 76 }, 6, 42, Left, (c, t.bg));
        let (s, c) = volts(app, t.dim);
        cell(lcd, s.as_str(), W - 37, 6, 30, Right, (c, t.bg));
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        name(lcd, lines(s.as_str(), if TALL { 6 } else { 12 }, W - 18), (9, 19, W - 18, size - 26), 20, 2, Left, (ink(&v.snap), t.bg));
        // As wide as the drawing, it says.
        back(lcd, 9, size - 5, W - 18, 11, t.bg);
        fill(lcd, 9, size, W - 18, 1, t.line);
        for (x, d) in [(9, 1), (W - 10, -1)] {
            fill(lcd, x, size - 5, 1, 11, t.line);
            for k in 1..6 {
                fill(lcd, x + d * k, size - k / 2, 1, k / 2 * 2 + 1, t.line);
            }
        }
        cell(lcd, mhz(side.hz, 5).as_str(), W / 2 - 30, size - 4, 60, Mid, (t.accent, t.bg));
        let (mut s, by) = (Str::new(), shift_by(side));
        tones(&mut s, side);
        for (x, s) in columns.into_iter().zip([power(side), s.as_str(), by.as_str()]) {
            cell(lcd, if s.is_empty() { "--" } else { s }, x + 5, table + 3, if TALL && x == 2 { 24 } else { 36 }, Left, (t.text, t.bg));
        }
    }
    if v.has(METER) {
        let level = v.m.level as i32 * high;
        let color = if v.m.tx { t.alert } else if v.m.live { t.text } else { t.line };
        // Five turns, less high towards the ends.
        let curve = |x: i32| level * wave(x * 5 * 4096 / long) / LEVELS * wave(x * 2048 / long) >> 16;
        let area = Rectangle::new(Point::new(8, mid - high), Size::new(long as u32, 2 * high as u32 + 1));
        let pixels = area.points().map(|p| {
            let (x, y) = (p.x - 8, mid - p.y);
            let (a, b) = (curve(x), curve(x + 1));
            if y >= a.min(b) && y <= a.max(b) { color } else if y == 0 { t.line } else { ground(p.x, p.y, t.bg) }
        });
        lcd.fill_contiguous(&area, pixels).ok();
        let mut s = Str::new();
        if let Some(dbm) = v.m.dbm {
            s.write_str("-").ok();
            num(&mut s, dbm.unsigned_abs(), 1);
            s.write_str("dBm").ok();
        }
        let (x, y) = if TALL { (W - 49, 114) } else { (W - 48, 66) };
        cell(lcd, reading(&v.m).as_str(), x, y, 42, Right, (t.accent, t.bg));
        let (x, y) = if TALL { (7, 114) } else { (W - 48, 78) };
        cell(lcd, s.as_str(), x, y, 42, if TALL { Left } else { Right }, (t.dim, t.bg));
    }
    other(lcd, app, v, 7, table + 16, W - 14, t.bg);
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
