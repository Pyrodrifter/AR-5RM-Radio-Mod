// Metro: the map of a line. Your channel is the large stop, the line lights up with the
// signal, and the branch goes to the other side.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

/// A stop on the line: a ring, and in a large one a light.
#[inline(never)]
fn stop(lcd: &mut impl Lcd, x: i32, y: i32, r: i32, light: Rgb565) {
    let t = theme::t();
    for (r, c) in [(r, t.text), (r - 3, t.bg), (r - 6, light)] {
        for dy in -r..=r {
            let half = (0..=r).rev().find(|k| k * k + dy * dy <= r * r + r).unwrap_or(0);
            fill(lcd, x - half, y + dy, 2 * half + 1, 1, c);
        }
    }
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    let light = if v.m.tx { t.alert } else if v.m.live { t.ok } else { t.line };
    if v.has(BASE) {
        fill(lcd, 0, 0, W, 14, t.text);
        if TALL {
            for k in 0..17 {
                fill(lcd, 14 + k, 118 + k, 7, 1, t.warn);
            }
            fill(lcd, 34, 130, W - 34, 5, t.warn);
            stop(lcd, 17, 28, 5, t.bg);
            stop(lcd, 17, 104, 5, t.bg);
        } else {
            for k in 0..20 {
                fill(lcd, 100 + k, 84 + k, 7, 1, t.warn);
            }
            fill(lcd, 123, 99, W - 123, 5, t.warn);
            stop(lcd, 22, 80, 5, t.bg);
            stop(lcd, 136, 80, 5, t.bg);
        }
    }
    if v.has(STATUS) {
        text(lcd, "LINE", 4, 2, t.bg);
        cell(lcd, SIDES[i], 34, 2, 6, Left, (t.bg, t.text));
        // A colour behind what needs your attention.
        let (s, c) = state(app, &v.snap);
        let on = v.snap.is_transmitting || v.snap.key_locked || v.snap.vox;
        let len = if on { s.as_str().len() as i32 * 6 } else { 0 };
        cell(lcd, s.as_str(), 48, 2, len, Left, (t.bg, c));
        cell(lcd, if on { "" } else { s.as_str() }, 48 + len, 2, 42 - len, Left, (t.bg, t.text));
        let (s, c) = volts(app, t.text);
        cell(lcd, s.as_str(), W - 34, 2, 30, Right, (t.bg, c));
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        let c = (ink(&v.snap), t.bg);
        let (hz, more) = (mhz(side.hz, 5), details(side));
        if TALL {
            cell(lcd, number(side).as_str(), 36, 23, 18, Left, (t.text, t.bg));
            name(lcd, lines(s.as_str(), 6, W - 40), (36, 38, W - 40, 46), 16, 3, Left, c);
            cell(lcd, hz.as_str(), 36, 88, 84, Left, (t.accent, t.bg));
            cell(lcd, more.as_str(), 36, 100, W - 38, Left, (t.dim, t.bg));
        } else {
            name(lcd, lines(s.as_str(), 12, W - 12), (6, 18, W - 12, 24), 16, 3, Left, c);
            cell(lcd, hz.as_str(), 6, 49, 54, Left, (t.accent, t.bg));
            cell(lcd, more.as_str(), 66, 49, W - 72, Left, (t.dim, t.bg));
            cell(lcd, number(side).as_str(), 63, 94, 18, Mid, (t.text, t.bg));
        }
    }
    if v.has(LIVE) {
        let (x, y) = if TALL { (17, 62) } else { (72, 80) };
        stop(lcd, x, y, 10, light);
    }
    if v.has(METER) {
        // The line between the stops, lit from where it starts.
        let (long, parts) = if TALL { (104, [(0, 8), (19, 45), (66, 84), (95, 104)]) } else { (W, [(0, 17), (28, 62), (83, 131), (142, W)]) };
        let on = if v.m.live { long * v.m.level as i32 / LEVELS } else { 0 };
        for (a, b) in parts {
            let m = on.clamp(a, b);
            for (a, b, c) in [(a, m, light), (m, b, t.accent)] {
                if TALL {
                    fill(lcd, 14, 118 - b, 7, b - a, c);
                } else {
                    fill(lcd, a, 77, b - a, 7, c);
                }
            }
        }
        let (x, y) = if TALL { (W - 46, 23) } else { (6, 94) };
        cell(lcd, reading(&v.m).as_str(), x, y, 42, if TALL { Right } else { Left }, (t.dim, t.bg));
    }
    other(lcd, app, v, 6, H - if TALL { 18 } else { 16 }, W - 12, t.bg);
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
