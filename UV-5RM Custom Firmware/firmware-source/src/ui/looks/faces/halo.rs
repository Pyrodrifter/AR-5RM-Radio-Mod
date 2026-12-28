// Halo: rings. Your channel is inside the large one, which is its signal; the other side is a
// small one next to it, and the battery one more. With dual watch on both are the same size.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

/// A ring open at the bottom, `on` of its 30 parts lit, from the text's colour to the accent.
/// With `was`, how many were lit, only the ones between are drawn.
#[inline(never)]
fn ring(lcd: &mut impl Lcd, (cx, cy, r, wide): (i32, i32, i32, i32), on: i32, was: Option<i32>, solid: Option<Rgb565>) {
    let t = theme::t();
    let shade = |k: i32| {
        if k >= on { t.card_hi } else { solid.unwrap_or_else(|| blend(t.dim, t.accent, k * 16 / 30 / 2 * 2)) }
    };
    // A row at a time, and of each only the stretch left and right that is ring.
    let part = |x: i32, y: i32| {
        let d = (2 * x + 1) * (2 * x + 1) + (2 * y + 1) * (2 * y + 1);
        d >= 4 * (r - wide) * (r - wide) && d < 4 * r * r
    };
    let (from, to) = was.map_or((0, 30), |was| (was.min(on), was.max(on)));
    for x0 in [-r, 0] {
        // The parts to draw in this half, and the rows from one's end to the other's.
        let (from, to) = if x0 < 0 { (from, to.min(15)) } else { (from.max(15), to) };
        if from >= to {
            continue;
        }
        let high = |k: i32, r: i32| RING[k as usize].1 as i32 * r / 100;
        let ends = [high(from, r), high(to, r), high(from, r - wide), high(to, r - wide)];
        let rows = if to - from == 15 { (-r, r * 3 / 4) } else { (ends.into_iter().fold(r, i32::min) - 1, ends.into_iter().fold(-r, i32::max) + 2) };
        for y in rows.0.max(-r)..rows.1.min(r * 3 / 4) {
            let Some(a) = (x0..x0 + r).find(|&x| part(x, y)) else { continue };
            let b = (a..x0 + r).find(|&x| !part(x, y)).unwrap_or(x0 + r);
            let row = (a..b).map(|x| {
                // Which of the 30 parts this is: between which two directions.
                let past = |k: usize| RING[k].0 as i32 * (2 * y + 1) - RING[k].1 as i32 * (2 * x + 1) >= 0;
                (if x0 < 0 { 0 } else { 14 }..30).find(|&k| past(k) && !past(k + 1)).map_or(t.bg, |k| shade(k as i32))
            });
            lcd.fill_contiguous(&Rectangle::new(Point::new(cx + a, cy + y), Size::new((b - a) as u32, 1)), row).ok();
        }
    }
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let lit = |i: usize| {
        let solid = if v.m.tx && v.main() == i { Some(t.alert) } else if v.heard_on(i) { None } else { Some(t.dim) };
        (v.level(i) * 30 / LEVELS, solid)
    };
    let was = v.was.map(|was| was as i32 * 30 / LEVELS);
    let (s, sc) = state(app, &v.snap);
    let (volt, vc) = volts(app, t.dim);
    if v.dual() {
        // One in the upper left and one in the lower right corner, each with its text beside it.
        let r = 31;
        for i in 0..2 {
            let side = &v.snap.sides[i];
            let (cx, cy) = if i == 0 { (33, 32) } else { (W - 33, H - 24) };
            let (x, w, align) = if i == 0 { (69, W - 71, Left) } else { (2, W - 71, Right) };
            let y = if i == 0 { 2 } else { H - if TALL { 60 } else { 58 } };
            if v.has(TITLE | LIVE) {
                let c = if v.main() == i { ink(&v.snap) } else { t.text };
                name(lcd, lines(title(app, &v.snap, i).as_str(), 6, w), (x, y, w, 33), 13, 2, align, (c, t.bg));
                let tone = tone_text(side);
                let more = if !TALL { details(side) } else { tone };
                cell(lcd, under(v, i, &title(app, &v.snap, i)).as_str(), x, y + 36, w, align, (t.dim, t.bg));
                cell(lcd, more.as_str(), x, y + 46, w, align, (t.dim, t.bg));
                big(lcd, SIDES[i], cx - 12, cy - 16, 24, 14, 17, 3, Mid, (if v.main() == i { t.accent } else { t.dim }, t.bg));
                cell(lcd, number(side).as_str(), cx - 9, cy + 4, 18, Mid, (t.text, t.bg));
            }
            if v.has(LIVE) || v.has(METER) && v.m.side as usize == i {
                let (on, solid) = lit(i);
                ring(lcd, (cx, cy, r, 6), on, was, solid);
            }
        }
        if v.has(STATUS) {
            let y = if TALL { H / 2 - 3 } else { H / 2 - 5 };
            cell(lcd, s.as_str(), 4, y, 42, Left, (sc, t.bg));
            if TALL {
                cell(lcd, volt.as_str(), W - 28, y, 24, Right, (vc, t.bg));
            } else {
                cell(lcd, volt.as_str(), 52, y, 24, Left, (vc, t.bg));
            }
        }
        return;
    }
    let (i, o) = (v.main(), 1 - v.main());
    let (side, off) = (&v.snap.sides[i], &v.snap.sides[o]);
    let (cx, cy, r) = if TALL { (64, 61, 60) } else { (62, 64, 60) };
    // The small ring, and the battery's.
    let (ox, oy) = if TALL { (20, 141) } else { (140, 88) };
    let (bx, by) = if TALL { (112, 141) } else { (143, 16) };
    if v.has(TITLE) {
        cell(lcd, tag(&v.snap, i).as_str(), cx - 21, cy - 41, 42, Mid, (t.accent, t.bg));
        let s = title(app, &v.snap, i);
        name(lcd, lines(s.as_str(), 6, 88), (cx - 44, cy - 24, 88, 44), 16, 3, Mid, (ink(&v.snap), t.bg));
        cell(lcd, under(v, i, &s).as_str(), cx - 24, cy + 26, 48, Mid, (t.dim, t.bg));
        // Around it, on the arc's open end or in the column beside it.
        let (by, tone) = (shift(side), tone_text(side));
        if TALL {
            cell(lcd, power(side), 2, 112, 24, Left, (t.dim, t.bg));
            cell(lcd, by, 32, 112, 18, Left, (t.dim, t.bg));
            cell(lcd, tone.as_str(), 56, 112, 36, Left, (t.dim, t.bg));
            cell(lcd, if mode(side) == "FM" { "" } else { mode(side) }, W - 28, 112, 26, Right, (t.dim, t.bg));
        } else {
            cell(lcd, power(side), W - 32, 46, 30, Right, (t.dim, t.bg));
            cell(lcd, by, W - 32, 56, 30, Right, (t.dim, t.bg));
            cell(lcd, tone.as_str(), W - 66, 2, 30, Right, (t.dim, t.bg));
            cell(lcd, if mode(side) == "FM" { "" } else { mode(side) }, W - 55, 12, 24, Right, (t.dim, t.bg));
        }
    }
    if v.has(TITLE | LIVE) {
        let c = v.glow(o, t.dim);
        cell(lcd, SIDES[o], ox - 4, oy - 9, 8, Mid, (t.accent, t.bg));
        cell(lcd, number(off).as_str(), ox - 9, oy + 1, 18, Mid, (c, t.bg));
        let s = title(app, &v.snap, o);
        if TALL {
            name(lcd, lines(s.as_str(), 8, 57), (40, 126, 57, 28), 8, 2, Left, (c, t.bg));
        } else {
            cell(lcd, s.as_str(), W - 74, 115, 72, Right, (c, t.bg));
        }
    }
    if v.has(METER | LIVE) {
        cell(lcd, reading(&v.m).as_str(), cx - 18, cy + 37, 36, Mid, (t.accent, t.bg));
        // Without a change of sides only the one that is heard moves.
        for (k, at) in [(i, (cx, cy, r, 7)), (o, (ox, oy, 17, 4))] {
            if v.has(LIVE) || v.m.side as usize == k {
                let (on, solid) = lit(k);
                ring(lcd, at, on, was, solid);
            }
        }
    }
    if v.has(STATUS) {
        ring(lcd, (bx, by, 14, 3), app.battery_bars().min(4) as i32 * 30 / 4, None, Some(volts(app, t.accent).1));
        cell(lcd, &volt.as_str()[..3], bx - 9, by - 5, 18, Mid, (vc, t.bg));
        if TALL {
            cell(lcd, s.as_str(), 2, 2, 24, Left, (sc, t.bg));
        } else {
            cell(lcd, s.as_str(), W - 42, 34, 42, Right, (sc, t.bg));
        }
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 14), top: 17, row: 16, gap: 0, left: 12, right: 12, foot: 0, big: false, wheel: false, round: true, edge: (2, 2, 2, 2) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    for k in 0..8 {
        fill(lcd, k * W / 8, 14, W / 8, 1, blend(t.dim, t.accent, 2 * k));
    }
    (t.text, t.dim, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    if away == Some(0) {
        round(lcd, 3, y, W - 6, 16, t.accent);
        round(lcd, 5, y + 2, W - 10, 12, t.card);
        (t.text, t.accent, t.card)
    } else {
        (t.text, t.dim, t.bg)
    }
}
