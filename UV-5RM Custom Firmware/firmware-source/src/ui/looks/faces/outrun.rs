// Outrun: an 80s sunset. The sun rises as the station gets stronger.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = false;

/// The horizon, and the sun's size.
const LAND: i32 = if TALL { 94 } else { 76 };
const SUN: i32 = 34;

/// The evening sky, two colours mixed in eight steps with a dither between them.
fn ground(x: i32, y: i32, bg: Rgb565) -> Rgb565 {
    over(x, y, bg, bg, 0)
}

/// The rim around the big letters has the colour of the top of the sky.
fn over(x: i32, y: i32, bg: Rgb565, _: Rgb565, k: i32) -> Rgb565 {
    if y >= LAND {
        return bg;
    }
    let t = theme::t();
    let step = (y * 32 / LAND + [0, 2, 3, 1][((y & 1) * 2 + (x & 1)) as usize]) / 4;
    blend(t.bg, t.line, step * (16 - k) / 16 * 2)
}

fn rim() -> Rgb565 {
    theme::t().bg
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    let (cx, top) = (W / 2, if TALL { 112 } else { 88 });
    if v.has(BASE) {
        back(lcd, 0, 0, W, LAND, t.bg);
        let area = Rectangle::new(Point::new(0, LAND), Size::new(W as u32, (H - LAND) as u32));
        let grid = blend(t.bg, t.accent, 10);
        let pixels = area.points().map(|p| {
            let d = p.y - LAND;
            let across = [0, 3, 7, 13, 22, 35, 52].contains(&d);
            if across || (p.x - cx).rem_euclid(9 + d * 25 / (H - LAND)) == 0 { grid } else { t.bg }
        });
        lcd.fill_contiguous(&area, pixels).ok();
        fill(lcd, 5, top, W - 10, H - top - 3, t.bg);
        icons::draw_outline(lcd, Point::new(5, top), Size::new(W as u32 - 10, (H - top - 3) as u32), t.ok);
    }
    if v.has(STATUS) {
        cell(lcd, tag(&v.snap, i).as_str(), 5, 3, 36, Left, (t.warn, t.bg));
        let (s, c) = state(app, &v.snap);
        let (x, y) = if TALL { (5, 14) } else { (45, 3) };
        cell(lcd, s.as_str(), x, y, 42, Left, (if c == t.dim { t.text } else { c }, t.bg));
        let (s, c) = volts(app, t.text);
        cell(lcd, s.as_str(), W - 29, 3, 24, Right, (c, t.bg));
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        let (y, h) = if TALL { (28, 28) } else { (16, 24) };
        big(lcd, s.as_str(), 3, y, W - 6, 18, h, 3, Mid, (ink(&v.snap), t.bg));
        let (row, freq) = if TALL { (top + 15, 104) } else { (top + 3, 54) };
        cell(lcd, mhz(side.hz, 5).as_str(), 9, top + 3, freq, if TALL { Mid } else { Left }, (t.text, t.bg));
        cell(lcd, details(side).as_str(), W - 9 - if TALL { 110 } else { 84 }, row, if TALL { 110 } else { 84 }, if TALL { Mid } else { Right }, (t.accent, t.bg));
    }
    if v.has(METER) {
        let (x, y) = if TALL { (W - 35, 14) } else { (91, 3) };
        cell(lcd, reading(&v.m).as_str(), x, y, 30, Right, (t.text, t.bg));
        let (hi, lo) = if v.m.tx { (t.alert, t.accent) } else if v.m.live { (t.warn, t.accent) } else { (t.dim, t.dim) };
        let up = 5 + v.m.level as i32 * (SUN - 5) / LEVELS;
        let area = Rectangle::new(Point::new(cx - SUN, LAND - SUN), Size::new(SUN as u32 * 2, SUN as u32));
        let pixels = area.points().map(|p| {
            let (dx, dy, low) = (2 * (p.x - cx) + 1, p.y - LAND + up - SUN, LAND - 1 - p.y);
            // Bands of sky across it, wider towards the horizon.
            let band = low < 24 && (low % 6 == 3 || low < 12 && low % 6 == 2);
            if band || dx * dx + 4 * dy * dy > 4 * SUN * SUN {
                ground(p.x, p.y, t.bg)
            } else {
                blend(lo, hi, low * 8 / SUN * 2)
            }
        });
        lcd.fill_contiguous(&area, pixels).ok();
    }
    other(lcd, app, v, 9, H - 20, W - 18, t.bg);
}

pub(super) const MENU: Menu = Menu { title: (0, 13), top: 17, row: 14, gap: 1, left: 11, right: 11, foot: 0, big: false, wheel: false, round: false, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    for (k, y) in [13, 15].into_iter().enumerate() {
        fill(lcd, 0, y, W, 1, blend(t.accent, t.bg, 8 * k as i32));
    }
    (t.text, t.warn, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    if away == Some(0) {
        icons::draw_outline(lcd, Point::new(4, y), Size::new(W as u32 - 8, 13), t.ok);
        (t.text, t.accent, t.bg)
    } else {
        (t.accent, t.dim, t.bg)
    }
}
