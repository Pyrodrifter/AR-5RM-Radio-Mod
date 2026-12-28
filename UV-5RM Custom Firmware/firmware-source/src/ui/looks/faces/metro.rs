// Metro: a station. The channel's name is on the sign, the line below lights up with the
// signal, and its last stop is the other side. With dual watch on there are two signs,
// and the ring fills up instead.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

/// A ring `wide` thick, in the second colour from `level` rows above its bottom on. Rows
/// behind the bar across it are left out.
#[inline(never)]
fn hoop(lcd: &mut impl Lcd, (x, y, r, wide): (i32, i32, i32, i32), bar: i32, level: i32, (c, lit): (Rgb565, Rgb565)) {
    let half = |r: i32, dy: i32| (0..=r).rev().find(|k| k * k + dy * dy <= r * r + r);
    for dy in -r..=r {
        if dy.abs() * 2 <= bar {
            continue;
        }
        let c = if r - dy < level { lit } else { c };
        let a = half(r, dy).unwrap_or(0);
        match half(r - wide, dy) {
            Some(b) if dy.abs() <= r - wide => {
                fill(lcd, x - a, y + dy, a - b, 1, c);
                fill(lcd, x + b + 1, y + dy, a - b, 1, c);
            }
            _ => fill(lcd, x - a, y + dy, 2 * a + 1, 1, c),
        }
    }
}

/// A stop on the line: a ring, and in a large one a light.
#[inline(never)]
fn stop(lcd: &mut impl Lcd, x: i32, y: i32, r: i32, light: Rgb565) {
    let t = theme::t();
    disc(lcd, x, y, r, t.text);
    disc(lcd, x, y, r - 3, t.bg);
    if r > 6 {
        disc(lcd, x, y, r - 6, light);
    }
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    let (what, sc) = state(app, &v.snap);
    let (volt, vc) = volts(app, t.dim);
    if v.dual() {
        for k in 0..2 {
            let side = &v.snap.sides[k];
            let (cx, cy, r, x, w) = if TALL { (64, 32 + k as i32 * 75, 32, 2, W - 4) } else { (39 + k as i32 * 82, 39, 38, k as i32 * 82, 78) };
            if v.has(METER | LIVE) {
                let level = v.level(k) * (2 * r + 1) / LEVELS;
                hoop(lcd, (cx, cy, r, if TALL { 7 } else { 8 }), 24, level, (if k == i { t.accent } else { t.line }, v.glow(k, t.dim)));
            }
            if v.has(TITLE | LIVE) {
                let s = title(app, &v.snap, k);
                let c = if k == i && typing(&v.snap) { t.warn } else if v.glow(k, t.text) != t.text { v.glow(k, t.text) } else { t.text };
                // The bar: large letters where they fit, or two lines of small ones.
                fill(lcd, x, cy - 12, w, 4, c);
                fill(lcd, x, cy + 8, w, 5, c);
                if TALL || s.as_str().len() <= 7 {
                    big(lcd, s.as_str(), x + 3, cy - 8, w - 6, 14, 16, 3, Mid, (t.bg, c));
                    fill(lcd, x, cy - 8, 3, 16, c);
                    fill(lcd, x + w - 3, cy - 8, 3, 16, c);
                } else {
                    let [a, b] = lines(s.as_str(), 7, 78);
                    fill(lcd, x, cy - 12, w, 25, c);
                    cell(lcd, a, x + 2, cy - 10, w - 4, Mid, (t.bg, c));
                    cell(lcd, b, x + 2, cy, w - 4, Mid, (t.bg, c));
                }
                let q = if TALL { 12 } else { 13 };
                big(lcd, SIDES[k], cx - 7, cy - 13 - q + if TALL { 2 } else { 0 }, 15, 11, q - 2, 2, Mid, (if k == i { t.text } else { t.dim }, t.bg));
                cell(lcd, number(side).as_str(), cx - 9, cy + 14, 18, Mid, (t.dim, t.bg));
                let under = under(v, k, &s);
                let tone = tone_text(side);
                if TALL {
                    let y = cy + 33;
                    cell(lcd, power(side), 2, cy - 31, 24, Left, (t.dim, t.bg));
                    cell(lcd, under.as_str(), 2, y, 42, Left, (t.accent, t.bg));
                    cell(lcd, shift(side), W / 2 - 9, y, 18, Mid, (t.dim, t.bg));
                    cell(lcd, tone.as_str(), W - 38, y, 36, Right, (t.dim, t.bg));
                } else {
                    cell(lcd, under.as_str(), x + 18, 80, 42, Mid, (t.accent, t.bg));
                    cell(lcd, power(side), x + 4, 91, 24, Left, (t.dim, t.bg));
                    cell(lcd, shift(side), x + 28, 91, 18, Mid, (t.dim, t.bg));
                    cell(lcd, tone.as_str(), x + 40, 91, 36, Right, (t.dim, t.bg));
                }
            }
        }
        if !TALL && v.has(BASE) {
            fill(lcd, 39, 107, 82, 4, t.accent);
            stop(lcd, 39, 108, 5, t.bg);
            stop(lcd, 121, 108, 5, t.bg);
        }
        let y = H - 10;
        if v.has(STATUS) {
            cell(lcd, what.as_str(), 2, y, 42, Left, (sc, t.bg));
            cell(lcd, volt.as_str(), W - 26, y, 24, Right, (vc, t.bg));
        }
        if v.has(METER) {
            cell(lcd, reading(&v.m).as_str(), W / 2 - 18, y, 36, Mid, (t.text, t.bg));
        }
        return;
    }
    let side = &v.snap.sides[i];
    // The sign, half its bar's height, and the line.
    let (cx, cy, r, half, line) = if TALL { (64, 50, 47, 15, 115) } else { (80, 45, 43, 13, 97) };
    if v.has(BASE | LIVE) {
        hoop(lcd, (cx, cy, r, 11), 2 * half, 0, (v.glow(i, t.accent), t.accent));
    }
    if v.has(BASE) {
        fill(lcd, 2, cy - half, W - 4, 2 * half + 1, t.text);
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        let bar = if typing(&v.snap) { t.warn } else { t.text };
        name(lcd, lines(s.as_str(), 12, 999), (6, cy - half + 3, W - 12, 2 * half - 5), 15, 3, Mid, (t.bg, bar));
        cell(lcd, tag(&v.snap, i).as_str(), cx - 15, cy - half - 12, 30, Mid, (t.text, t.bg));
        cell(lcd, under(v, i, &s).as_str(), cx - 21, cy + half + 3, 42, Mid, (t.accent, t.bg));
        let (by, tone) = (shift_by(side), tone_text(side));
        cell(lcd, power(side), 2, 2, 24, Left, (t.dim, t.bg));
        if TALL {
            cell(lcd, tone.as_str(), 2, 89, 32, Left, (t.dim, t.bg));
            cell(lcd, by.as_str(), 2, 99, 42, Left, (t.dim, t.bg));
        } else {
            cell(lcd, tone.as_str(), 2, 62, 36, Left, (t.dim, t.bg));
            cell(lcd, by.as_str(), 2, 73, 42, Left, (t.dim, t.bg));
        }
    }
    if v.has(STATUS) {
        cell(lcd, volt.as_str(), W - 26, 2, 24, Right, (vc, t.bg));
        let (x, y) = if TALL { (W - 44, 99) } else { (W - 38, 73) };
        cell(lcd, what.as_str(), x, y, W - 2 - x, Right, (sc, t.bg));
    }
    let end = W - 10;
    if v.has(METER | LIVE) {
        let (x, y) = if TALL { (W - 34, 89) } else { (W - 38, 62) };
        cell(lcd, reading(&v.m).as_str(), x, y, W - 2 - x, Right, (t.text, t.bg));
        // The train's way along the line: small stops, and a ring at each end.
        let from = 19;
        let (long, n) = (end - 8 - from, 8);
        // Heard on the other side, it comes from there.
        let k = v.m.side as usize & 1;
        let on = if v.m.live { long * v.m.level as i32 / LEVELS } else { 0 };
        let lit = v.glow(k, t.accent);
        let (a, b, c) = if k == i { (on, lit, t.accent) } else { (long - on, t.accent, lit) };
        fill(lcd, from, line, a, 5, b);
        fill(lcd, from + a, line, long - a, 5, c);
        for q in 1..n {
            let x = long * q / n;
            fill(lcd, from + x, line - 4, 3, 4, if (x < a) == (k == i) && v.m.live { lit } else { t.accent });
        }
    }
    if v.has(LIVE) {
        stop(lcd, 10, line + 2, 8, v.glow(i, t.accent));
        stop(lcd, end, line + 2, 8, v.glow(o, t.line));
    }
    if v.has(TITLE | LIVE) {
        // The last stop's name.
        let s = title(app, &v.snap, o);
        let c = v.glow(o, t.text);
        let y = line + 15;
        cell(lcd, SIDES[o], 2, y + if TALL { 10 } else { 3 }, 6, Left, (t.dim, t.bg));
        if TALL {
            name(lcd, lines(s.as_str(), 9, 999), (12, y, W - 14, 29), 12, 2, Right, (c, t.bg));
        } else {
            big(lcd, s.as_str(), 12, y, W - 14, 11, 14, 2, Right, (c, t.bg));
        }
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 14), top: 14, row: 16, gap: 0, left: 25, right: 4, foot: 0, big: false, wheel: false, round: false, edge: (5, 0, 0, 0) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.text);
    (t.bg, t.bg, t.text)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    let Some(away) = away else { return (t.dim, t.dim, t.bg) };
    // A stop on the line, and the large one where you are.
    fill(lcd, 10, y, 5, 16, t.accent);
    if away == 0 {
        stop(lcd, 12, y + 8, 7, t.ok);
        (t.accent, t.accent, t.bg)
    } else {
        stop(lcd, 12, y + 8, 4, t.bg);
        (t.text, t.dim, t.bg)
    }
}
