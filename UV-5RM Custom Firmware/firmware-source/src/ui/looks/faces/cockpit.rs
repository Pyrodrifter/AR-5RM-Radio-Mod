// Cockpit: an aircraft's display. The radio panel on top has the active frequency and the
// standby one, a tape on each side the signal and the battery, and below is a graph of the
// signal over the last two minutes. With dual watch on both radios are active.

const HIST: usize = W as usize - 4;
const TICKS: bool = true;
const CLEARS: bool = true;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, hist: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    let half = W / 2 - 6;
    // The part with the tapes, the horizon in it, and the graph.
    let (top, sky, foot, graph) = if TALL { (30, 66, 110, 124) } else { (28, 58, 91, 104) };
    let (left, mid) = (30, W - 60);
    if v.has(BASE) {
        for x in [0, W - half] {
            fill(lcd, x, 0, half, 26, t.card);
        }
        fill(lcd, left, sky, mid, 1, t.text);
        fill(lcd, left, sky + 1, mid, foot - sky - 1, t.card);
        // The scales.
        for (at, s) in [(12, "40"), (8, "9"), (4, "5"), (0, "1")] {
            let y = foot - 12 - at * (foot - top - 12) / LEVELS;
            cell(lcd, s, 2, y, 12, Right, (t.dim, t.bg));
            fill(lcd, 16, y + 5, 3, 1, t.dim);
        }
        for (at, s) in [(10, "8"), (3, "7")] {
            let y = foot - 12 - at * (foot - top - 12) / LEVELS;
            text(lcd, s, W - 12, y, t.dim);
            fill(lcd, W - 18, y + 5, 3, 1, t.dim);
        }
    }
    if v.has(TITLE | LIVE) {
        for (x, k) in [(0, i), (W - half, 1 - i)] {
            let on = k == i || v.dual();
            let c = v.glow(k, if on { if k == i { ink(&v.snap) } else { t.text } } else { t.dim });
            cell(lcd, tag(&v.snap, k).as_str(), x + 2, 1, 30, Left, (if on { t.accent } else { t.dim }, t.card));
            cell(lcd, if on { "ACT" } else if TALL { "SBY" } else { "STBY" }, x + half - if TALL { 19 } else { 25 }, 1, if TALL { 18 } else { 24 }, Right, (c, t.card));
            big(lcd, tuned(app, v, k).as_str(), x + 3, 12, half - 6, 9, 12, 2, Left, (c, t.card));
        }
        // An arrow each way, or with both active a link.
        for k in 0..4 {
            if v.dual() {
                fill(lcd, W / 2 - 1 - k, 10 + k, 2 * k + 2, 1, t.accent);
                fill(lcd, W / 2 - 1 - k, 16 - k, 2 * k + 2, 1, t.accent);
            } else {
                fill(lcd, W / 2 - 4 + k, 8 - k, 1, 2 * k + 1, t.dim);
                fill(lcd, W / 2 + 3 - k, 18 - k, 1, 2 * k + 1, t.dim);
            }
        }
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        name(lcd, lines(s.as_str(), if TALL { 6 } else { 8 }, if TALL { 60 } else { mid }), (left, top, mid, sky - top - 2), 14, 2, Mid, (ink(&v.snap), t.bg));
        let y = if TALL { [sky + 13, sky + 23, sky + 33] } else { [sky + 12, sky + 22, 0] };
        let by = shift_by(side);
        cell(lcd, mhz(side.tx_hz, 3).as_str(), left + 2, y[0], mid - 4, Left, (t.alert, t.card));
        if TALL {
            cell(lcd, by.as_str(), left + 2, y[1], mid - 4, Left, (t.text, t.card));
        } else {
            cell(lcd, by.as_str(), left + 48, y[0], mid - 50, Right, (t.text, t.card));
        }
        let y = if TALL { y[2] } else { y[1] };
        cell(lcd, tone_text(side).as_str(), left + 2, y, 36, Left, (t.warn, t.card));
        cell(lcd, mode(side), left + 38, y, mid - 40, Right, (t.text, t.card));
    }
    if v.has(TITLE | STATUS) {
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), left + 2, sky + 2, mid - 28, Left, (c, t.card));
        cell(lcd, power(side), W - left - 26, sky + 2, 24, Right, (t.warn, t.card));
    }
    if v.has(STATUS) {
        let (s, c) = volts(app, t.ok);
        cell(lcd, s.as_str(), W - 26, foot + 1, 24, Right, (c, t.bg));
        // From 6.6 to 8.4 V.
        let on = (app.battery_voltage_cv() as i32 - 660) * LEVELS / 180;
        tape(lcd, W - 27, top, foot, on, c);
    }
    if v.has(METER | LIVE) {
        cell(lcd, reading(&v.m).as_str(), 2, foot + 1, 36, Left, (t.text, t.bg));
        tape(lcd, 21, top, foot, v.m.level as i32, v.glow(v.m.side as usize & 1, t.dim));
    }
    // Only this second's column and the cursor ahead of it, except the first time.
    let (now, high) = (v.now as usize % HIST, H - graph - 1);
    for x in 0..HIST {
        if v.has(BASE) || x == now {
            let h = hist[x] as i32 * high / LEVELS;
            fill(lcd, 2 + x as i32, graph, 1, high - h, t.card);
            fill(lcd, 2 + x as i32, graph + high - h, 1, h, t.ok);
        }
    }
    fill(lcd, 2 + ((now + 1) % HIST) as i32, graph, 1, high, t.accent);
}

/// One of the two tapes, in as many steps as the signal has.
#[inline(never)]
fn tape(lcd: &mut impl Lcd, x: i32, top: i32, foot: i32, on: i32, c: Rgb565) {
    let t = theme::t();
    for k in 0..LEVELS {
        let (a, b) = (foot - k * (foot - top) / LEVELS, foot - (k + 1) * (foot - top) / LEVELS);
        fill(lcd, x, b + 1, 6, a - b - 1, if k < on { c } else { t.card_hi });
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 13), top: 15, row: 14, gap: 1, left: 22, right: 5, foot: 0, big: false, wheel: false, round: false, edge: (3, 0, 0, 0) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    fill(lcd, 0, 13, W, 1, t.accent);
    (t.accent, t.dim, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, k: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    let Some(away) = away else { return (t.dim, t.dim, t.bg) };
    // Its number, and the row itself, in two boxes.
    let (a, b, c) = if away == 0 { (t.accent, t.card_hi, t.accent) } else { (t.card, t.card, t.text) };
    let mut s = Str::new();
    num(&mut s, k as u32 + 1, 2);
    fill(lcd, 0, y, 17, 13, a);
    text(lcd, s.as_str(), 3, y + 2, if away == 0 { t.bg } else { t.dim });
    fill(lcd, 18, y, W - 18, 13, b);
    (c, if away == 0 { t.accent } else { t.dim }, b)
}
