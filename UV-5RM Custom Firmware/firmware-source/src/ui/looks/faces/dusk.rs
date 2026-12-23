// Dusk: mountains and a moon. The stars come out as the signal gets stronger.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = false;

/// Where the last hill's flat begins, and the moon.
const LAND: i32 = if TALL { 112 } else { 88 };
const MOON: (i32, i32) = if TALL { (106, 30) } else { (138, 29) };

/// The whole landscape, which shows between and behind the letters on it.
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
    if y >= LAND || bg == t.card {
        return (bg, bg, 0);
    }
    if y > LAND - 40 {
        for (up, high, turn, mix) in [(2, 5, 1100, 0), (11, 8, 2500, 8), (22, 10, 300, 16)] {
            let v = wave(x * 34 + turn) + wave(x * 87 + 2 * turn) / 2;
            if y >= LAND - up - (high * v >> 8) {
                return (t.card, t.card_hi, mix);
            }
        }
    }
    let (dx, dy) = (x - MOON.0, y - MOON.1);
    if dx * dx + dy * dy <= 140 {
        return (t.text, t.bg, if (dx + 4) * (dx + 4) + (dy + 3) * (dy + 3) <= 9 { 4 } else { 0 });
    }
    let step = (y * 32 / LAND + [0, 2, 3, 1][((y & 1) * 2 + (x & 1)) as usize]) / 4;
    (t.bg, t.line, step * 2)
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    if v.has(BASE) {
        back(lcd, 0, 0, W, LAND, t.bg);
        fill(lcd, 0, LAND, W, H - LAND, t.card);
    }
    if v.has(STATUS) {
        cell(lcd, tag(&v.snap, i).as_str(), 5, 3, 36, Left, (t.text, t.bg));
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), 48, 3, 42, Left, (c, t.bg));
        let (s, c) = volts(app, t.dim);
        cell(lcd, s.as_str(), W - 29, 3, 24, Right, (c, t.bg));
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        let c = (ink(&v.snap), t.bg);
        if TALL {
            name(lcd, lines(s.as_str(), 6, W - 14), (7, 46, W - 14, 50), 17, 2, Left, c);
        } else {
            big(lcd, s.as_str(), 7, 45, W - 14, 15, 24, 2, Left, c);
        }
        cell(lcd, mhz(side.hz, 5).as_str(), 6, LAND + 3, 54, Left, (t.text, t.card));
        let (x, y) = if TALL { (6, LAND + 13) } else { (W - 84, LAND + 3) };
        cell(lcd, details(side).as_str(), x, y, 78, if TALL { Left } else { Right }, (t.dim, t.card));
    }
    if v.has(METER) {
        let on = if v.m.tx { t.alert } else if v.m.live { t.text } else { t.dim };
        for k in 0..LEVELS {
            let lit = k < v.m.level as i32;
            // A star, one in three a big one.
            let (x, y) = (6 + k * 5 % 13 * if TALL { 6 } else { 9 }, 18 + k * 11 % 24);
            back(lcd, x - 1, y - 1, 3, 3, t.bg);
            if lit {
                fill(lcd, x, y, 1, 1, on);
                if k % 3 == 0 {
                    fill(lcd, x - 1, y, 3, 1, on);
                    fill(lcd, x, y - 1, 1, 3, on);
                }
            }
            let c = if !lit { t.card_hi } else if v.m.live { on } else { t.dim };
            fill(lcd, 7 + k * if TALL { 6 } else { 8 }, LAND + if TALL { 26 } else { 18 }, 3, 3, c);
        }
        cell(lcd, reading(&v.m).as_str(), W - 38, LAND + if TALL { 22 } else { 14 }, 32, Right, (t.text, t.card));
    }
    other(lcd, app, v, 6, H - 15, W - 12, t.card);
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
