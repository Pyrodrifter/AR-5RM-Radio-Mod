// Halo: the signal is a ring around the channel's number.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    let (cx, cy, r) = if TALL { (64, 56, 50) } else { (43, 57, 40) };
    let c = (t.text, t.bg);
    if v.has(STATUS) {
        cell(lcd, SIDES[i], 3, 2, 8, Left, (t.accent, t.bg));
        let (s, sc) = state(app, &v.snap);
        let (x, y) = if TALL { (3, 96) } else { (87, 2) };
        cell(lcd, s.as_str(), x, y, 42, Left, (sc, t.bg));
        let (s, sc) = volts(app, t.dim);
        cell(lcd, s.as_str(), W - 30, 2, 28, Right, (sc, t.bg));
    }
    if v.has(TITLE) {
        big(lcd, number(side).as_str(), cx - if TALL { 33 } else { 28 }, cy - 18, if TALL { 66 } else { 56 }, 20, if TALL { 32 } else { 28 }, 4, Mid, c);
        let s = title(app, &v.snap, i);
        let c = (ink(&v.snap), t.bg);
        if TALL {
            big(lcd, s.as_str(), 4, 109, W - 8, 13, 18, 3, Mid, c);
            cell(lcd, mhz(side.hz, 3).as_str(), 2, 130, 44, Left, (t.dim, t.bg));
            cell(lcd, details(side).as_str(), 48, 130, W - 50, Right, (t.dim, t.bg));
        } else {
            name(lcd, lines(s.as_str(), 5, 71), (87, 18, 71, 44), 14, 3, Left, c);
            cell(lcd, mhz(side.hz, 5).as_str(), 87, 66, 56, Left, (t.dim, t.bg));
            let mut row = Str::new();
            row.write_str(power(side)).ok();
            row.write_str(" ").ok();
            row.write_str(shift(side)).ok();
            cell(lcd, row.as_str(), 87, 78, 54, Left, (t.dim, t.bg));
            let mut row = Str::new();
            tones(&mut row, side);
            cell(lcd, row.as_str(), 87, 90, 54, Left, (t.dim, t.bg));
        }
    }
    if v.has(METER) {
        cell(lcd, reading(&v.m).as_str(), cx - 18, cy + 15, 36, Mid, (t.accent, t.bg));
        let lit = v.m.level as i32 * 30 / LEVELS;
        let shade = |k: i32| {
            if k >= lit {
                t.card_hi
            } else if v.m.tx {
                t.alert
            } else if v.m.live {
                blend(t.dim, t.accent, k * 16 / 30 / 2 * 2)
            } else {
                t.dim
            }
        };
        // A row at a time, and of each only the stretch left and right that is ring.
        let on = |x: i32, y: i32| {
            let d = (2 * x + 1) * (2 * x + 1) + (2 * y + 1) * (2 * y + 1);
            d >= 4 * (r - 7) * (r - 7) && d < 4 * r * r
        };
        for y in -r..r * 3 / 4 {
            for x0 in [-r, 0] {
                let Some(a) = (x0..x0 + r).find(|&x| on(x, y)) else { continue };
                let b = (a..x0 + r).find(|&x| !on(x, y)).unwrap_or(x0 + r);
                let row = (a..b).map(|x| {
                    // Which of the 30 parts this is: between which two directions.
                    let past = |k: usize| RING[k].0 as i32 * (2 * y + 1) - RING[k].1 as i32 * (2 * x + 1) >= 0;
                    (0..30).find(|&k| past(k) && !past(k + 1)).map_or(t.bg, |k| shade(k as i32))
                });
                lcd.fill_contiguous(&Rectangle::new(Point::new(cx + a, cy + y), Size::new((b - a) as u32, 1)), row).ok();
            }
        }
    }
    other(lcd, app, v, 4, H - 17, W - 8, t.bg);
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
