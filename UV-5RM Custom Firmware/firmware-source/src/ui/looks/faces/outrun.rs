// Outrun: down the coast road at sunset. The name is in chrome, the sun rises as the station
// gets stronger, and the car in front has the other side on its licence plate.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = false;

/// The horizon, and the sun's size.
const LAND: i32 = if TALL { 107 } else { 84 };
const SUN: i32 = 32;
/// The car: its left edge, the top of its roof, and its width and height.
const CAR: (i32, i32, i32, i32) = if TALL { (14, 113, 100, 43) } else { (30, 87, 100, 39) };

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

/// The lower half of the large letters reflects the road.
fn chrome(ink: Rgb565, py: i32, h: i32) -> Rgb565 {
    let t = theme::t();
    if h > 16 && ink == t.text && py * 2 > h {
        if py * 2 < h + 5 { t.line } else { t.accent }
    } else {
        ink
    }
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    let side = &v.snap.sides[i];
    let cx = W / 2;
    let (x, y, w, h) = CAR;
    if v.has(BASE) {
        back(lcd, 0, 0, W, LAND, t.bg);
        // The road between two verges, with its lines running towards the sun.
        let area = Rectangle::new(Point::new(0, LAND), Size::new(W as u32, (H - LAND) as u32));
        let verge = blend(t.bg, t.line, 8);
        let pixels = area.points().map(|p| {
            let (d, a) = (p.y - LAND, (p.x - cx).abs());
            let edge = 14 + d * 2;
            if d == 0 || (edge..edge + 2 + d / 12).contains(&a) {
                t.accent
            } else if a < edge {
                t.bg
            } else if [3, 7, 13, 22, 35].contains(&d) { t.line } else { verge }
        });
        lcd.fill_contiguous(&area, pixels).ok();
        // The car from behind: tyres, body, roof, and the rear window.
        for x in [x + 5, x + w - 21] {
            fill(lcd, x, y + h - 9, 16, 9, t.bg);
        }
        let shell = t.card_hi;
        for k in 0..13 {
            fill(lcd, x + 20 - k / 2, y + k, w - 40 + k / 2 * 2, 1, shell);
        }
        for k in 0..8 {
            fill(lcd, x + 25 - k / 2, y + 3 + k, w - 50 + k / 2 * 2, 1, t.bg);
        }
        round(lcd, x, y + 12, w, h - 16, shell);
        fill(lcd, x + 3, y + 13, w - 6, 1, t.dim);
        fill(lcd, x + 4, y + 16, w - 8, 6, t.bg);
        fill(lcd, x, y + h - 8, w, 2, t.bg);
    }
    if v.has(METER | LIVE) {
        // The lights across its back are the meter: from the outside in, all of it when you brake to talk.
        let half = (w - 12) / 2 / 4;
        for k in 0..half {
            let on = v.m.tx || k * LEVELS < v.m.level as i32 * half;
            let c = if v.m.tx { t.alert } else if !on { t.card } else if v.m.live { t.warn } else { t.dim };
            fill(lcd, x + 6 + k * 4, y + 17, 3, 4, c);
            fill(lcd, x + w - 9 - k * 4, y + 17, 3, 4, c);
        }
    }
    if v.has(TITLE | LIVE) {
        // The plate, lit with dual watch on.
        let s = title(app, &v.snap, o);
        let c = v.glow(o, if v.dual() { t.text } else { t.dim });
        let (pw, py) = (82, y + h - if TALL { 19 } else { 15 });
        fill(lcd, cx - pw / 2, py, pw, 11, c);
        cell(lcd, s.as_str(), cx - 37, py + 1, 74, Mid, (t.bg, c));
    }
    let (row, more) = if TALL { (15, 68) } else { (14, 46) };
    if v.has(STATUS) {
        cell(lcd, tag(&v.snap, i).as_str(), 4, 2, 36, Left, (t.warn, t.bg));
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), if TALL { 46 } else { 52 }, 2, 42, Left, (if urgent(&v.snap) { c } else { t.text }, t.bg));
        let (s, c) = volts(app, t.text);
        cell(lcd, s.as_str(), W - 28, 2, 24, Right, (c, t.bg));
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        let area = if TALL { (2, row, W - 4, 49) } else { (2, row, W - 4, 29) };
        let [a, b] = lines(s.as_str(), if TALL { 7 } else { 12 }, area.2);
        if TALL && b.is_empty() {
            back(lcd, 2, row, W - 4, 8, t.bg);
            big(lcd, a, 2, row + 8, W - 4, 20, 32, 3, Mid, (ink(&v.snap), t.bg));
            back(lcd, 2, row + 40, W - 4, 9, t.bg);
        } else if TALL {
            big(lcd, a, 2, row, W - 4, 18, 24, 3, Mid, (ink(&v.snap), t.bg));
            back(lcd, 2, row + 24, W - 4, 1, t.bg);
            big(lcd, b, 2, row + 25, W - 4, 18, 24, 3, Mid, (ink(&v.snap), t.bg));
        } else {
            big(lcd, a, 2, row, W - 4, 20, 29, 3, Mid, (ink(&v.snap), t.bg));
        }
        let mut s = under(v, i, &s);
        s.write_str(" ").ok();
        let d = details(side);
        let d = d.as_str();
        let d = if TALL { d.split_once(' ').map_or(d, |(_, b)| b) } else { d };
        s.write_str(&d[..d.len().min(23 - s.as_str().len())]).ok();
        cell(lcd, s.as_str(), 2, more, W - 4, Mid, (t.text, t.bg));
    }
    if v.has(METER | LIVE) {
        // The sun, behind the car's roof.
        let (hi, lo) = if v.m.tx { (t.alert, t.accent) } else if v.m.live { (t.warn, t.accent) } else { (t.dim, t.dim) };
        let sun = LAND - more - 10;
        let up = 5 + v.m.level as i32 * (sun - 5) / LEVELS;
        let area = Rectangle::new(Point::new(cx - SUN, LAND - sun), Size::new(SUN as u32 * 2, sun as u32));
        let pixels = area.points().map(|p| {
            let (dx, dy, low) = (2 * (p.x - cx) + 1, p.y - LAND + up - SUN, LAND - 1 - p.y);
            // Bands of sky across it, wider towards the horizon.
            let band = low < 24 && (low % 6 == 3 || low < 12 && low % 6 == 2);
            if band || dx * dx + 4 * dy * dy > 4 * SUN * SUN {
                ground(p.x, p.y, t.bg)
            } else {
                blend(lo, hi, (low * 8 / SUN).min(8) * 2)
            }
        });
        lcd.fill_contiguous(&area, pixels).ok();
        cell(lcd, reading(&v.m).as_str(), W - 31, LAND - 12, 30, Right, (t.text, blend(t.bg, t.line, 14)));
    }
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
