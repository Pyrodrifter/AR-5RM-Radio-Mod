// Topo: a hiking map, over the whole screen. Both sides are places on it with a label each, and
// the trail between them fills up with the signal. The legend has the scale, which is the signal
// meter, and a compass. With dual watch on both labels are the same size.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = false;

/// From side A's place to side B's.
const TRAIL: [(i32, i32); 7] = if TALL {
    [(20, 62), (34, 72), (30, 84), (52, 88), (68, 78), (88, 84), (106, 78)]
} else {
    [(16, 50), (30, 61), (50, 56), (68, 66), (92, 59), (112, 67), (140, 59)]
};
/// Where the legend begins.
const LEGEND: i32 = H - 14;

/// The ground's height in contour lines.
fn height(x: i32, y: i32) -> i32 {
    let v = 6 * wave(x * 21 + 384) + 5 * wave(y * 28 + x * 9) + 4 * wave((x + y) * 16 + 1304);
    (v + 4350) / 435
}

fn ground_at(x: i32, y: i32) -> Rgb565 {
    let t = theme::t();
    let h = height(x, y);
    if h < 5 {
        t.card
    } else if h != height(x + 1, y) || h != height(x, y + 1) {
        if h % 4 == 2 { t.line } else { t.card_hi }
    } else {
        t.bg
    }
}

/// A label's box: in the upper left corner for A, above the legend on the right for B.
fn label(k: usize, large: bool) -> (i32, i32, i32, i32) {
    let (w, h) = match (TALL, large) {
        (true, true) => (104, 46),
        (true, false) => (78, 26),
        (false, true) => (118, 38),
        (false, false) => (86, 16),
    };
    if k == 0 { (3, 3, w, h) } else { (W - 3 - w, LEGEND - 4 - h, w, h) }
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let large = |k: usize| k == i || v.dual();
    if v.has(BASE) {
        let land = Rectangle::new(Point::new(0, 0), Size::new(W as u32, LEGEND as u32));
        lcd.fill_contiguous(&land, land.points().map(|p| ground_at(p.x, p.y))).ok();
        fill(lcd, 0, LEGEND, W, 1, t.text);
        fill(lcd, 0, LEGEND + 1, W, H - LEGEND - 1, t.bg);
        for k in 0..2 {
            let (x, y, w, h) = label(k, large(k));
            fill(lcd, x, y, w, h, t.text);
            fill(lcd, x + 1, y + 1, w - 2, h - 2, t.bg);
        }
        // North.
        let (x, y) = if TALL { (W - 12, 14) } else { (W - 15, 18) };
        disc(lcd, x, y, 10, t.text);
        disc(lcd, x, y, 9, t.bg);
        for k in 0..7 {
            fill(lcd, x - k / 3, y - 7 + k, 2 * (k / 3) + 1, 1, t.accent);
            fill(lcd, x - k / 3, y + 7 - k, 2 * (k / 3) + 1, 1, t.dim);
        }
    }
    for k in 0..2 {
        let side = &v.snap.sides[k];
        let (x, y, w, h) = label(k, large(k));
        if v.has(TITLE | LIVE) {
            let s = title(app, &v.snap, k);
            let c = v.glow(k, if k == i { ink(&v.snap) } else if v.dual() { t.text } else { t.dim });
            if large(k) {
                let high = h - 18;
                name(lcd, lines(s.as_str(), if TALL { 8 } else { 12 }, w - 10), (x + 5, y + 4, w - 10, high), 14, 3, Left, (c, t.bg));
                cell(lcd, under(v, k, &s).as_str(), x + 5, y + h - 12, 42, Left, (t.accent, t.bg));
                let mut more = tone_text(side);
                more.write_str(" ").ok();
                more.write_str(shift(side)).ok();
                cell(lcd, more.as_str(), x + 53, y + h - 12, w - 57, Left, (t.dim, t.bg));
            } else {
                let y = y + (h - 14) / 2 + 2;
                cell(lcd, s.as_str(), x + 5, y, w - 10, Left, (c, t.bg));
            }
            // Its place on the map: a flag for the one in use, a hut for the other.
            let (px, py) = TRAIL[if k == 0 { 0 } else { 6 }];
            let c = v.glow(k, if k == i { t.accent } else { t.text });
            disc(lcd, px, py, 5, t.text);
            disc(lcd, px, py, 4, c);
            cell(lcd, SIDES[k], px - 2, py - 4, 6, Left, (t.bg, c));
        }
    }
    if v.has(METER | LIVE) {
        // The trail starts where somebody is heard.
        let from_b = v.m.side == 1;
        let color = v.glow(v.m.side as usize & 1, t.dim);
        for k in 4..33 {
            let ((ax, ay), (bx, by), d) = (TRAIL[k / 6], TRAIL[k / 6 + 1], k as i32 % 6);
            let at = if from_b { 36 - k as i32 } else { k as i32 };
            let on = at * LEVELS < v.m.level as i32 * 36;
            fill(lcd, ax + (bx - ax) * d / 6 - 1, ay + (by - ay) * d / 6 - 1, 3, 2, if on { color } else { t.text });
        }
        // The scale of the map, black and white in turns.
        let (x, y, step) = if TALL { (4, LEGEND + 5, 3) } else { (4, LEGEND + 5, 5) };
        fill(lcd, x, y - 1, step * LEVELS + 2, 6, t.text);
        for k in 0..LEVELS {
            let c = if k < v.m.level as i32 { color } else if k % 4 < 2 { t.text } else { t.bg };
            fill(lcd, x + 1 + k * step, y, step, 4, c);
        }
        cell(lcd, reading(&v.m).as_str(), x + step * LEVELS + 4, LEGEND + 3, 30, Left, (t.text, t.bg));
    }
    if v.has(STATUS) {
        // The battery at the end of the legend, or what needs attention.
        let (s, c) = state(app, &v.snap);
        let (volt, vc) = volts(app, t.text);
        let on = urgent(&v.snap);
        let w = if TALL { 40 } else { 50 };
        let x = W - w - 1;
        fill(lcd, x, LEGEND + 1, w + 1, 13, if on { c } else { t.bg });
        if on {
            cell(lcd, s.as_str(), x + 2, LEGEND + 3, w - 4, Mid, (t.bg, c));
        } else if TALL {
            cell(lcd, volt.as_str(), x + 13, LEGEND + 3, 24, Right, (vc, t.bg));
        } else {
            cell(lcd, power(&v.snap.sides[i]), x, LEGEND + 3, 24, Left, (t.dim, t.bg));
            cell(lcd, volt.as_str(), x + 26, LEGEND + 3, 24, Right, (vc, t.bg));
        }
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 14), top: 16, row: 14, gap: 1, left: 18, right: 9, foot: 0, big: false, wheel: false, round: false, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.text);
    (t.bg, t.bg, t.text)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    if away.is_some() {
        // The trail, with the flag where you are.
        for k in 0..2 {
            fill(lcd, 6, y + 2 + k * 7, 2, 4, t.dim);
        }
    }
    if away == Some(0) {
        icons::draw_outline(lcd, Point::new(14, y), Size::new(W as u32 - 18, 13), t.text);
        fill(lcd, 4, y, 1, 14, t.text);
        for k in 0..7 {
            fill(lcd, 5, y + k, 2 + 2 * k.min(6 - k), 1, t.accent);
        }
        (t.text, t.accent, t.bg)
    } else {
        (t.text, t.dim, t.bg)
    }
}
