// Cassette: a mixtape. The tape on the reels is the battery, and they turn while somebody talks.

const HIST: usize = 1;
const TICKS: bool = true;
const CLEARS: bool = true;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    // The shell, the name's height, and the meters.
    let (x, y, w, h, high, vu) = if TALL { (3, 15, 122, 93, 25, 113) } else { (6, 2, 148, 85, 18, 91) };
    let (mid, left, top) = (x + w / 2, x + 7, y + 6);
    let wide = w - 14;
    // The stripes, with the window below them.
    let stripes = top + 17 + high;
    if v.has(BASE) {
        round(lcd, x, y, w, h, t.card_hi);
        round(lcd, x + 1, y + 1, w - 2, h - 2, t.card);
        round(lcd, left, top, wide, h - 21, t.text);
        fill(lcd, left + 4, top + 13, wide - 8, 1, blend(t.text, t.bg, 4));
        for (k, c) in [t.accent, t.warn, t.ok].into_iter().enumerate() {
            fill(lcd, left, stripes + 2 * k as i32, wide, 2, c);
        }
        for k in 0..12 {
            fill(lcd, mid - 39 - k / 3, y + h - 12 + k, 78 + k / 3 * 2, 1, t.bg);
        }
        for (k, s) in ["L", "R"].into_iter().enumerate() {
            text(lcd, s, 4, vu - 2 + 9 * k as i32, t.dim);
        }
    }
    if v.has(TITLE) {
        let c = (t.bg, t.text);
        cell(lcd, tag(&v.snap, i).as_str(), left + 4, top + 2, 36, Left, c);
        cell(lcd, mhz(side.hz, 5).as_str(), left + wide - 58, top + 2, 54, Right, c);
        let s = title(app, &v.snap, i);
        // On a coloured strip while something is being typed.
        let c = (t.bg, if typing(&v.snap) { t.warn } else { t.text });
        big(lcd, s.as_str(), left + 3, top + 15, wide - 6, 14, high, if TALL && s.as_str().len() > 9 { 2 } else { 3 }, Mid, c);
        cell(lcd, details(side).as_str(), mid - 39, y + h - 11, 78, Mid, (t.dim, t.bg));
    }
    if v.has(STATUS) {
        let (s, c) = state(app, &v.snap);
        let at = if TALL { (4, 3) } else { (W - 48, vu + 3) };
        cell(lcd, s.as_str(), at.0, at.1, 42, Left, (c, t.bg));
        let (s, c) = volts(app, if TALL { t.dim } else { t.text });
        let at = if TALL { (W - 28, 3, t.bg) } else { (W - 32, y + h - 12, t.card) };
        cell(lcd, s.as_str(), at.0, at.1, 24, Right, (c, at.2));
    }
    if v.has(LIVE | STATUS) || v.has(TICK) && v.m.live {
        let tape = 2 * app.battery_bars().min(4) as i32;
        let turned = v.m.live && v.now & 1 != 0;
        let area = Rectangle::new(Point::new(mid - 34, stripes + 8), Size::new(68, 18));
        let pixels = area.points().map(|p| {
            // In half pixels from the middle of the nearest reel.
            let second = p.x >= mid;
            let (dx, dy) = (2 * (p.x - mid + if second { -21 } else { 21 }) + 1, 2 * (p.y - stripes - 17) + 1);
            let far = dx * dx + dy * dy;
            let r = 2 * if second { 14 - tape } else { 6 + tape };
            let (a, b) = if turned { (dy, dx) } else { (dx, dy) };
            let spoke = b.abs() < 2 || (a * 222 - b * 128).abs() < 420 || (a * 222 + b * 128).abs() < 420;
            if far <= 144 {
                if far <= 40 || spoke && far > 80 { t.card } else { t.text }
            } else if far <= r * r {
                t.bg
            } else {
                t.card
            }
        });
        lcd.fill_contiguous(&area, pixels).ok();
    }
    if v.has(METER) {
        let step = if TALL { 6 } else { 7 };
        for k in 0..LEVELS {
            let c = if k >= v.m.level as i32 { t.card } else if !v.m.live { t.dim } else if v.m.tx { t.alert } else if k < 9 { t.ok } else { t.accent };
            for y in [vu, vu + 9] {
                fill(lcd, 13 + k * step, y, step - 1, 6, c);
            }
        }
        let at = if TALL { (W - 34, vu + 3, t.dim, t.bg) } else { (x + 2, y + h - 12, t.text, t.card) };
        cell(lcd, reading(&v.m).as_str(), at.0, at.1, 30, if TALL { Right } else { Left }, (at.2, at.3));
    }
    other(lcd, app, v, 4, H - if TALL { 20 } else { 16 }, W - 8, t.bg);
}

pub(super) const MENU: Menu = Menu { title: (1, 13), top: 24, row: 14, gap: 1, left: 13, right: 13, foot: 0, big: false, wheel: false, round: true, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, 21, t.bg);
    round(lcd, 3, 0, W - 6, 18, t.text);
    for (k, c) in [t.accent, t.warn, t.ok].into_iter().enumerate() {
        fill(lcd, 3, 14 + 2 * k as i32, W - 6, 2, c);
    }
    (t.bg, t.bg, t.text)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    if away == Some(0) {
        round(lcd, 3, y, W - 6, 13, t.text);
        (t.bg, t.bg, t.text)
    } else {
        (t.text, t.dim, t.bg)
    }
}
