// Nixie: a clock of glowing tubes. The name is on a brass plate, a magic eye closes as the
// signal gets stronger, and the other side has small tubes. With dual watch on there are two
// rows of tubes.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

/// A frequency in six tubes of `w` by `h`, the last three `gap` further on, or below, lit by
/// `glow` with `power` sixteenths.
#[inline(never)]
fn tubes(lcd: &mut impl Lcd, s: &str, (x, y, w, h): (i32, i32, i32, i32), step: (i32, i32, i32), base: bool, (glow, power): (Rgb565, i32)) {
    let t = theme::t();
    let small = h < 30;
    let place = |k: i32| if step.2 > 0 { (x + k % 3 * step.0, y + k / 3 * step.2) } else { (x + k * step.0 + if k > 2 { step.1 } else { 0 }, y) };
    // From the last digit back, as a low frequency has fewer.
    let mut digits = s.bytes().rev().filter(|&b| b != b'.');
    for k in (0..6).rev() {
        let (x, y) = place(k);
        let foot = if small { 2 } else { 4 };
        if base {
            round(lcd, x, y, w, h, t.line);
            round(lcd, x + 1, y + 1, w - 2, h - 2, t.card);
            fill(lcd, x + 2, y + h - foot, w - 4, foot, t.line);
        }
        let ch = digits.next().unwrap_or(b' ');
        let (gx, gy, gw, gh) = if small { (x + 2, y + 3, w - 4, h - 7) } else { (x + 3, y + 5, w - 6, h - 12) };
        if ch == b' ' {
            fill(lcd, gx, gy, gw, gh, t.card);
            continue;
        }
        // A white hot wire, and the light around it.
        let far_out = if small { 4 } else { 6 };
        let end = (far_out * 8 + 8) * (far_out * 8 + 8);
        glyph(lcd, ch, gx, gy, gw, gh, far_out, |far, _, _| {
            if far < 150 && !small {
                t.text
            } else if far < if small { 240 } else { 460 } {
                blend(t.card, glow, power)
            } else {
                blend(t.card, glow, (end - far).max(0) * 5 / end * 2 * power / 32 * 2)
            }
        });
    }
}

/// The tube from an old radio's front: a green disc whose shadow closes with the signal.
#[inline(never)]
fn eye(lcd: &mut impl Lcd, (cx, cy, r): (i32, i32, i32), level: i32, (lit, awake): (Rgb565, bool)) {
    let t = theme::t();
    let area = Rectangle::new(Point::new(cx - r, cy - r), Size::new(2 * r as u32, 2 * r as u32));
    let (dark, full) = (blend(t.card, lit, 2), if awake { lit } else { blend(t.card, lit, 8) });
    let pixels = area.points().map(|p| {
        let (dx, dy) = (2 * (p.x - cx) + 1, 2 * (p.y - cy) + 1);
        let far = dx * dx + dy * dy;
        if far >= 4 * r * r {
            t.bg
        } else if far >= 4 * (r - 2) * (r - 2) {
            t.line
        } else if far < r * r * 2 / 3 {
            t.card
        } else if dy > 0 && dx.abs() * 10 < dy * (LEVELS + 1 - level) {
            dark
        } else {
            full
        }
    });
    lcd.fill_contiguous(&area, pixels).ok();
}

/// A brass plate with a screw at each end.
fn plate(lcd: &mut impl Lcd, x: i32, y: i32, w: i32, h: i32) {
    let t = theme::t();
    round(lcd, x, y, w, h, t.line);
    round(lcd, x + 1, y + 1, w - 2, h - 2, t.card_hi);
    for x in [x + 3, x + w - 5] {
        fill(lcd, x, y + h / 2 - 1, 2, 2, t.dim);
    }
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    let (s, sc) = state(app, &v.snap);
    let (volt, vc) = volts(app, t.dim);
    let eye_c = |k: usize| (if v.m.tx && k == i { t.alert } else { t.ok }, v.m.live && v.m.side as usize == k);
    // What a side's tubes show: with a name, that is on the plate.
    let plaque = |k: usize| {
        let s = title(app, &v.snap, k);
        if s == tuned(app, v, k) { under(v, k, &s) } else { s }
    };
    if v.dual() {
        let (h, tube) = if TALL { (76, (6, 20, 17, 44)) } else { (62, (30, 18, 18, 42)) };
        for k in 0..2 {
            let y = k as i32 * h;
            let (x, ty, w, th) = tube;
            if v.has(BASE) {
                plate(lcd, x - 1, y + 1, W - x - if TALL { 5 } else { 1 }, 14);
            }
            if v.has(TITLE | LIVE) {
                let c = v.glow(k, t.accent);
                let s = tuned(app, v, k);
                tubes(lcd, s.as_str(), (x, y + ty, w, th), (if TALL { 19 } else { 21 }, 5, 0), v.has(BASE), (if v.m.tx && k == i { t.alert } else { t.accent }, 16));
                cell(lcd, plaque(k).as_str(), x + 6, y + 3, if TALL { 78 } else { W - x - 50 }, Left, (if k == i { ink(&v.snap) } else { t.text }, t.card_hi));
                if !TALL {
                    big(lcd, SIDES[k], 4, y + 4, 18, 14, 18, 3, Mid, (if k == i { c } else { t.dim }, t.bg));
                } else {
                    cell(lcd, SIDES[k], W - 20, y + 3, 8, Right, (if k == i { c } else { t.dim }, t.card_hi));
                }
                if !TALL {
                    cell(lcd, power(&v.snap.sides[k]), W - 36, y + 3, 24, Right, (t.dim, t.card_hi));
                }
            }
            if v.has(METER | LIVE) {
                if TALL {
                    // No room for the eye beside six tubes: a row of small lamps under them.
                    for q in 0..23 {
                        fill(lcd, 7 + q * 5, y + 67, 3, 3, if q * LEVELS < v.level(k) * 23 { v.glow(k, t.dim) } else { t.card_hi });
                    }
                } else {
                    eye(lcd, (13, y + 42, 12), v.level(k), eye_c(k));
                }
            }
        }
        if v.has(STATUS) {
            let y = if TALL { H - 9 } else { H - 3 };
            if TALL {
                cell(lcd, s.as_str(), 6, y, 60, Left, (sc, t.bg));
                cell(lcd, volt.as_str(), W - 30, y, 24, Right, (vc, t.bg));
            } else {
                // One lamp for each quarter of the battery.
                for q in 0..4 {
                    fill(lcd, W - 34 + q * 8, y, 6, 2, if q < app.battery_bars() as i32 { vc } else { t.card_hi });
                }
                let on = urgent(&v.snap);
                fill(lcd, 30, y, 40, 2, if on { sc } else { t.bg });
            }
        }
        return;
    }
    let side = &v.snap.sides[i];
    // The tubes, the plate below them, the eye, and the small tubes.
    let (tube, step, py, seen, small) = if TALL {
        ((8, 2, 34, 45), (39, 0, 47), 97, (20, 138, 18), (47, 138, 11, 21))
    } else {
        ((4, 2, 23, 56), (25, 4, 0), 62, (22, 105, 20), (64, 101, 13, 25))
    };
    if v.has(BASE) {
        plate(lcd, 4, py, W - 8, 18);
        let (x, y) = if TALL { (121, 40) } else { (78, 51) };
        fill(lcd, x, y, 3, 3, t.text);
    }
    if v.has(TITLE | LIVE) {
        let s = tuned(app, v, i);
        tubes(lcd, s.as_str(), tube, step, v.has(BASE), (if v.m.tx { t.alert } else { t.accent }, 16));
        // The small ones, dimmer while nothing is there.
        let s = mhz(v.snap.sides[o].hz, 3);
        let c = if v.heard_on(o) { (t.ok, 16) } else { (t.accent, 10) };
        tubes(lcd, s.as_str(), small, (small.2 + 1, 3, 0), v.has(BASE), c);
    }
    if v.has(TITLE) {
        big(lcd, plaque(i).as_str(), 12, py + 3, W - 24, 13, 12, 2, Mid, (ink(&v.snap), t.card_hi));
        let y = py + if TALL { 19 } else { 20 };
        let x = if TALL { 46 } else { 50 };
        cell(lcd, power(side), x, y, 24, Left, (t.dim, t.bg));
        cell(lcd, shift(side), x + 27, y, 18, Left, (t.dim, t.bg));
        cell(lcd, tone_text(side).as_str(), if TALL { W - 36 } else { x + 48 }, y, 34, if TALL { Right } else { Left }, (t.dim, t.bg));
    }
    if v.has(METER | LIVE) {
        eye(lcd, seen, v.level(i), eye_c(i));
    }
    if v.has(STATUS) {
        // Beside the small tubes' letter.
        let y = if TALL { 152 } else { 91 };
        if TALL {
            cell(lcd, s.as_str(), 46, 127, 48, Left, (sc, t.bg));
            cell(lcd, volt.as_str(), W - 26, 127, 24, Right, (vc, t.bg));
        } else {
            cell(lcd, volt.as_str(), W - 28, py + 20, 24, Right, (vc, t.bg));
            cell(lcd, s.as_str(), 64, y, 60, Left, (sc, t.bg));
        }
    }
    if v.has(TITLE) {
        let y = if TALL { 144 } else { 109 };
        cell(lcd, SIDES[o], if TALL { 39 } else { 53 }, y, 6, Left, (t.dim, t.bg));
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 13), top: 17, row: 14, gap: 0, left: 12, right: 12, foot: 0, big: false, wheel: false, round: true, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    for k in 0..W / 6 {
        fill(lcd, 2 + k * 6, 13, 4, 2, t.line);
    }
    (t.accent, t.dim, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    if away == Some(0) {
        // One of its tubes, on its side.
        round(lcd, 4, y, W - 8, 14, t.accent);
        round(lcd, 5, y + 1, W - 10, 12, t.card);
        fill(lcd, 4, y + 4, 4, 6, t.accent);
        (t.text, t.accent, t.card)
    } else {
        (t.dim, t.dim, t.bg)
    }
}
