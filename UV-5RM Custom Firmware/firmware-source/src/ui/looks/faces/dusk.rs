// Dusk: a lake under a large moon, which is as full as the signal is strong. The other side
// is a boat on the water. With dual watch on the sky is A's and the lake is B's.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = false;

/// Where the lake begins, and the moon with its size.
const LAND: i32 = if TALL { 108 } else { 86 };
const MOON: (i32, i32, i32) = if TALL { (92, 38, 26) } else { (129, 32, 25) };
/// The lake's edge with dual watch on.
const HALF: i32 = H / 2;

/// The landscape, which shows between and behind the letters on it. The one with dual watch on is
/// asked for with the card's lighter colour.
fn ground(x: i32, y: i32, bg: Rgb565) -> Rgb565 {
    let (a, b, k) = place(x, y, bg);
    blend(a, b, k)
}

fn over(x: i32, y: i32, bg: Rgb565, ink: Rgb565, k: i32) -> Rgb565 {
    let (a, b, mix) = place(x, y, bg);
    if k == 0 { blend(a, b, mix) } else { blend(if mix < 8 { a } else { b }, ink, k) }
}

/// The two colours a place is a mix of, and how many sixteenths of the second.
#[inline(never)]
fn place(x: i32, y: i32, bg: Rgb565) -> (Rgb565, Rgb565, i32) {
    let t = theme::t();
    // The scan screen's frequency is on a plain card.
    if bg == t.card {
        return (bg, bg, 0);
    }
    let land = if bg == t.card_hi { HALF } else { LAND };
    if y >= land {
        // Water, darker with the distance from the shore, with a few ripples.
        let d = y - land;
        let ripple = d % 9 == 4 && (x * 5 + d * 13) % 47 < 17;
        return if ripple { (t.card_hi, t.card_hi, 0) } else { (t.card, t.bg, (d * 16 / (H - land)) / 4 * 2) };
    }
    if y > land - 26 {
        for (up, high, turn, mix) in [(1, 4, 1100, 0), (8, 7, 2500, 8)] {
            let v = wave(x * 34 + turn) + wave(x * 87 + 2 * turn) / 2;
            if y >= land - up - (high * v >> 8) {
                return (t.card, t.card_hi, mix);
            }
        }
    }
    let step = (y * 32 / land + [0, 2, 3, 1][((y & 1) * 2 + (x & 1)) as usize]) / 4;
    (t.bg, t.line, step * 2)
}

/// The moon, lit from the right as far as `on` of `of`.
#[inline(never)]
fn moon(lcd: &mut impl Lcd, (cx, cy, r): (i32, i32, i32), (on, of): (i32, i32), lit: Rgb565, sky: Rgb565) {
    let t = theme::t();
    let area = Rectangle::new(Point::new(cx - r, cy - r), Size::new(2 * r as u32 + 1, 2 * r as u32 + 1));
    // The edge of the light is half an ellipse: from its right edge at new to its left at full.
    let edge = r - 2 * r * on / of;
    let pixels = area.points().map(|p| {
        let (dx, dy) = (p.x - cx, p.y - cy);
        let far = dx * dx + dy * dy;
        if far > r * r + r / 2 {
            return ground(p.x, p.y, sky);
        }
        let inside = edge * edge * (r * r - dy * dy) / (r * r);
        let light = on > 0 && if edge < 0 { dx >= 0 || dx * dx <= inside } else { dx >= 0 && dx * dx >= inside };
        // Its seas.
        let sea = |x: i32, y: i32, r: i32| (dx - x) * (dx - x) + (dy - y) * (dy - y) <= r * r;
        let dark = sea(-r / 3, -r / 4, r / 3) || sea(r / 4, r / 3, r / 4) || sea(r / 3, -r / 3, r / 6);
        if light { if dark { blend(lit, t.bg, 2) } else { lit } } else { blend(t.bg, t.line, if dark { 4 } else { 6 }) }
    });
    lcd.fill_contiguous(&area, pixels).ok();
}

/// What a side says besides its name: `146.940 LOW - 100.0`.
fn about(v: &View, k: usize, s: &Str, n: usize) -> Str {
    let mut out = under(v, k, s);
    let d = details(&v.snap.sides[k]);
    let d = d.as_str();
    out.write_str(" ").ok();
    out.write_str(&d[..d.len().min(n - out.as_str().len())]).ok();
    out
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    let (what, sc) = state(app, &v.snap);
    let (volt, vc) = volts(app, t.dim);
    let lit = |k: usize| if !v.m.live { t.dim } else if v.m.tx && k == i { t.alert } else { t.text };
    if v.dual() {
        let sky = t.card_hi;
        if v.has(BASE) {
            back(lcd, 0, 0, W, H, sky);
        }
        for k in 0..2 {
            // A's in the sky and B's in the water, mirrored at the shore.
            let (y, row, small) = if TALL { ([30, 100][k], [57, 86][k], ([15, 144][k], 13)) } else { ([23, 84][k], [45, 71][k], ([12, 116][k], 10)) };
            if v.has(TITLE | LIVE) {
                let s = title(app, &v.snap, k);
                let c = if k == i && typing(&v.snap) { t.warn } else { v.glow(k, t.text) };
                let high = if TALL { 25 } else { 20 };
                big(lcd, s.as_str(), 6, y, W - 12, 15, high, 2, Left, (c, sky));
                cell(lcd, about(v, k, &s, if TALL { 19 } else { 25 }).as_str(), 6, row, W - 12, Left, (if k == i { t.text } else { t.dim }, sky));
                cell(lcd, tag(&v.snap, k).as_str(), 6, [3, H - 12][k], 30, Left, (if k == i { t.accent } else { t.dim }, sky));
            }
            if v.has(METER | LIVE) {
                moon(lcd, (W - small.1 - 6, small.0, small.1), (v.level(k), LEVELS), lit(k), sky);
            }
        }
        if v.has(STATUS) {
            cell(lcd, what.as_str(), 44, 3, 42, Left, (sc, sky));
            cell(lcd, volt.as_str(), 44, H - 12, 24, Left, (vc, sky));
        }
        return;
    }
    if v.has(BASE) {
        back(lcd, 0, 0, W, H, t.bg);
    }
    if v.has(METER | LIVE) {
        let k = v.m.side as usize & 1;
        moon(lcd, MOON, (v.m.level as i32, LEVELS), lit(k), t.bg);
        // Its light on the water, as wide as it is bright.
        for q in 0..6 {
            let y = LAND + 3 + q * if TALL { 7 } else { 6 };
            let most = 13 - q;
            let w = most * v.m.level as i32 / LEVELS;
            let dx = [0, 2, -1, 3, -2, 1][q as usize];
            back(lcd, MOON.0 - most + dx, y, 2 * most + 1, 1, t.bg);
            if w > 0 {
                fill(lcd, MOON.0 - w + dx, y, 2 * w + 1, 1, lit(k));
            }
        }
        let (x, y) = if TALL { (6, 54) } else { (6, 41) };
        cell(lcd, reading(&v.m).as_str(), x, y, 36, Left, (t.text, t.bg));
    }
    if v.has(STATUS) {
        cell(lcd, volt.as_str(), 6, 15, 24, Left, (vc, t.bg));
        cell(lcd, what.as_str(), if TALL { 6 } else { 42 }, if TALL { 27 } else { 15 }, 42, Left, (sc, t.bg));
    }
    if v.has(TITLE) {
        let side = &v.snap.sides[i];
        cell(lcd, tag(&v.snap, i).as_str(), 6, 3, 36, Left, (t.accent, t.bg));
        let s = title(app, &v.snap, i);
        let c = (ink(&v.snap), t.bg);
        if TALL {
            big(lcd, s.as_str(), 5, 68, W - 10, 15, 25, 2, Left, c);
            cell(lcd, about(v, i, &s, 19).as_str(), 6, 96, W - 12, Left, (t.text, t.bg));
        } else {
            big(lcd, s.as_str(), 6, 60, W - 12, 15, 22, 2, Left, c);
            cell(lcd, under(v, i, &s).as_str(), 6, 28, 42, Left, (t.text, t.bg));
            cell(lcd, power(side), 54, 28, 24, Left, (t.dim, t.bg));
            cell(lcd, shift(side), 82, 28, 18, Left, (t.dim, t.bg));
            cell(lcd, tone_text(side).as_str(), 54, 41, 36, Left, (t.dim, t.bg));
        }
    }
    if v.has(TITLE | LIVE) {
        // The boat, its light on when somebody is heard there, and its name beside it.
        let c = v.glow(o, if v.dual() { t.text } else { t.dim });
        let (x, y) = if TALL { (8, 134) } else { (8, 110) };
        for k in 0..5 {
            fill(lcd, x + k, y + 9 + k, 26 - 2 * k, 1, t.text);
        }
        for k in 0..16 {
            fill(lcd, x + 14, y - 8 + k, k * 2 / 3, 1, c);
            if k > 3 {
                fill(lcd, x + 12 - k / 2, y - 8 + k, k / 2, 1, t.dim);
            }
        }
        fill(lcd, x + 12, y - 9, 1, 18, t.text);
        let s = title(app, &v.snap, o);
        let (tx, ty) = if TALL { (40, y) } else { (40, y - 1) };
        cell(lcd, tag(&v.snap, o).as_str(), tx, ty - 12, 30, Left, (t.dim, t.bg));
        big(lcd, s.as_str(), tx, ty, if TALL { W - 44 } else { 84 }, 10, 14, 2, Left, (c, t.bg));
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 14), top: 16, row: 14, gap: 1, left: 18, right: 9, foot: 0, big: false, wheel: false, round: false, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(lcd: &mut impl Lcd) {
    // What the last row leaves of the sky.
    fill(lcd, 0, H - 8, W, 8, blend(theme::t().bg, theme::t().line, 8));
}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    // A few stars.
    for k in 0..W / 9 {
        fill(lcd, k * 9 + 4, (k & 1) * 12 + k % 3 / 2, 1, 1, t.text);
    }
    (t.text, t.dim, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    // The sky gets lighter towards the horizon.
    let sky = blend(t.bg, t.line, y * 5 / H * 2);
    fill(lcd, 0, y, W, MENU.row, sky);
    if away == Some(0) {
        round(lcd, 4, y + 3, 8, 8, t.text);
        (t.text, t.accent, sky)
    } else {
        (t.dim, t.dim, sky)
    }
}
