// Mochi: a cat that dozes until somebody calls, and hearts for the signal.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

const HEART: [u8; 6] = [54, 127, 127, 62, 28, 8];

/// Bits of a small picture, the leftmost pixel in the highest of `w`.
fn stamp(lcd: &mut impl Lcd, x: i32, y: i32, w: i32, rows: &[u8], color: Rgb565) {
    for (r, bits) in rows.iter().enumerate() {
        for k in 0..w {
            if bits >> (w - 1 - k) & 1 != 0 {
                fill(lcd, x + k, y + r as i32, 1, 1, color);
            }
        }
    }
}

fn cat(lcd: &mut impl Lcd, x: i32, y: i32, v: &View) {
    let t = theme::t();
    let colors = [t.bg, t.card, t.text, t.accent];
    let pixels = (0..48usize).flat_map(|y| (0..64usize).map(move |x| (if x < 32 { x } else { 63 - x }, y))).map(|(x, y)| {
        let k = y * 32 + x;
        colors[(CAT[k / 4] >> (k % 4 * 2) & 3) as usize]
    });
    lcd.fill_contiguous(&Rectangle::new(Point::new(x, y), Size::new(64, 48)), pixels).ok();
    for e in [16, 41] {
        if v.m.live {
            // Wide awake, with a glint.
            stamp(lcd, x + e, y + 22, 7, &[28, 62, 127, 127, 127, 127, 127, 62, 28], t.text);
            fill(lcd, x + e + 2, y + 24, 2, 2, t.card);
        } else {
            stamp(lcd, x + e, y + 27, 7, &[65, 34, 28], t.text);
        }
        fill(lcd, x + if e < 32 { 9 } else { 49 }, y + 33, 6, 3, blend(t.card, t.accent, 6));
    }
    fill(lcd, x + 31, y + 32, 2, 2, t.accent);
    if v.m.tx {
        stamp(lcd, x + 28, y + 35, 8, &[126, 255, 255, 255, 126, 60], t.accent);
    } else if v.m.live {
        stamp(lcd, x + 30, y + 36, 4, &[6, 15, 15, 6], t.accent);
    } else {
        stamp(lcd, x + 28, y + 35, 8, &[153, 102], t.text);
    }
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    // The speech bubble, and the panel below.
    let (bx, by, bw, bh) = if TALL { (3, 70, W - 6, 58) } else { (74, 16, 83, 68) };
    if v.has(BASE) {
        round(lcd, bx, by, bw, bh, t.text);
        round(lcd, bx + 1, by + 1, bw - 2, bh - 2, t.card);
        for k in 0..5 {
            // Its tip points at the cat.
            for (wide, c) in [(k, t.text), (k - 1, t.card)] {
                if TALL {
                    fill(lcd, 64 - wide, by - 4 + k, 2 * wide + 1, 1, c);
                } else {
                    fill(lcd, bx - 4 + k, 46 - wide, 1, 2 * wide + 1, c);
                }
            }
        }
        if !TALL {
            round(lcd, 3, 89, W - 6, 37, t.card);
        }
    }
    if v.has(STATUS) {
        cell(lcd, tag(&v.snap, i).as_str(), 5, 3, 36, Left, (t.dim, t.bg));
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), 46, 3, 44, Left, (c, t.bg));
        let (s, c) = volts(app, t.dim);
        cell(lcd, s.as_str(), W - 35, 3, 30, Right, (c, t.bg));
    }
    if v.has(LIVE) {
        cat(lcd, if TALL { 32 } else { 3 }, if TALL { 15 } else { 24 }, v);
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        let c = (ink(&v.snap), t.card);
        let (w, more) = (bw - 12, details(side));
        if TALL {
            name(lcd, lines(s.as_str(), 9, w), (bx + 6, by + 5, w, 27), 14, 3, Mid, c);
            cell(lcd, mhz(side.hz, 5).as_str(), bx + 6, by + 34, w, Mid, (t.dim, t.card));
            cell(lcd, more.as_str(), 4, 131, W - 8, Mid, (t.dim, t.bg));
        } else {
            name(lcd, lines(s.as_str(), 5, w), (bx + 6, by + 6, w, 43), 16, 3, Left, c);
            cell(lcd, mhz(side.hz, 5).as_str(), bx + 6, by + 54, w, Left, (t.dim, t.card));
            cell(lcd, more.as_str(), 62, 93, 90, Right, (t.dim, t.card));
        }
    }
    if v.has(METER) {
        let hearts = (v.m.level as i32 * 5 + LEVELS - 1) / LEVELS;
        let (x, y) = if TALL { (43, by + 47) } else { (9, 95) };
        for k in 0..5 {
            let c = if k >= hearts { t.card_hi } else if v.m.live { t.accent } else { t.dim };
            stamp(lcd, x + k * 9, y, 7, &HEART, c);
        }
    }
    let (y, bg) = if TALL { (H - 17, t.bg) } else { (108, t.card) };
    other(lcd, app, v, 8, y, W - 16, bg);
}

pub(super) const MENU: Menu = Menu { title: (0, 15), top: 16, row: 15, gap: 1, left: 19, right: 9, foot: 0, big: false, wheel: false, round: true, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    (t.text, t.accent, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    let c = match away {
        Some(0) => (t.bg, t.bg, t.accent),
        Some(_) => (t.text, t.dim, t.card),
        None => return (t.text, t.text, t.bg),
    };
    round(lcd, 3, y, W - 6, 14, c.2);
    stamp(lcd, 9, y + 4, 7, &HEART, if away == Some(0) { t.bg } else { t.card_hi });
    c
}
