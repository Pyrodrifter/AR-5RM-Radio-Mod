// Cassette: a mixtape in its case. The other side is written on the spine, the tape on the
// reels is the battery, and they turn while somebody talks. With dual watch on it is a deck
// with two of them.

const HIST: usize = 1;
const TICKS: bool = true;
const CLEARS: bool = true;

/// The window with the reels, `mid` in its middle: how much tape is on them, and whether they turned.
#[inline(never)]
fn reels(lcd: &mut impl Lcd, (mid, y): (i32, i32), tape: i32, turned: bool) {
    let t = theme::t();
    let area = Rectangle::new(Point::new(mid - 34, y), Size::new(68, 18));
    let pixels = area.points().map(|p| {
        // In half pixels from the middle of the nearest reel.
        let second = p.x >= mid;
        let (dx, dy) = (2 * (p.x - mid + if second { -21 } else { 21 }) + 1, 2 * (p.y - y - 9) + 1);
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

/// A tape: its shell, and the label with the stripes, which end `stripes` below its top.
#[inline(never)]
fn shell(lcd: &mut impl Lcd, (x, y, w, h): (i32, i32, i32, i32), stripes: i32, foot: i32) {
    let t = theme::t();
    round(lcd, x, y, w, h, t.card_hi);
    round(lcd, x + 1, y + 1, w - 2, h - 2, t.card);
    round(lcd, x + 5, y + 4, w - 10, h - foot, t.text);
    for (k, c) in [t.accent, t.warn, t.ok].into_iter().enumerate() {
        fill(lcd, x + 5, y + stripes + 2 * k as i32, w - 10, 2, c);
    }
}

/// A side's level as on a tape deck, green and then red.
#[inline(never)]
fn vu(lcd: &mut impl Lcd, v: &View, k: usize, (x, y, w): (i32, i32, i32), rows: i32) {
    let t = theme::t();
    let step = w / LEVELS;
    for q in 0..LEVELS {
        let c = if q >= v.level(k) { t.card } else if !v.m.live { t.dim } else if v.m.tx { t.alert } else if q < 9 { t.ok } else { t.accent };
        for r in 0..rows {
            fill(lcd, x + q * step, y + 7 * r, step - 1, 5, c);
        }
    }
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    let (what, sc) = state(app, &v.snap);
    let (volt, vc) = volts(app, t.dim);
    let tape = 2 * app.battery_bars().min(4) as i32;
    let turn = |k: usize| v.m.live && v.m.side as usize == k && v.now & 1 != 0;
    let roll = v.has(LIVE | STATUS) || v.has(TICK) && v.m.live;
    // On a coloured strip while something is being typed.
    let strip = |k: usize| (t.bg, if k == i && typing(&v.snap) { t.warn } else { t.text });
    if v.dual() {
        for k in 0..2 {
            let side = &v.snap.sides[k];
            let (x, y, w, h) = if TALL { (1, 1 + 75 * k as i32, W - 2, 73) } else { (1, 1 + 59 * k as i32, W - 2, 57) };
            let (high, mid) = if TALL { (17, x + w / 2 - 4) } else { (14, x + w / 2 + 10) };
            let stripes = 7 + high;
            if v.has(BASE) {
                shell(lcd, (x, y, w, h), stripes, if TALL { 25 } else { 13 });
            }
            if v.has(TITLE) {
                let s = title(app, &v.snap, k);
                big(lcd, s.as_str(), x + 8, y + 6, w - 16, 14, high, 3, Left, strip(k));
                let hz = under(v, k, &s);
                if TALL {
                    cell(lcd, hz.as_str(), x + 6, y + 60, 42, Left, (t.text, t.card));
                    cell(lcd, shift(side), x + 54, y + 60, 18, Mid, (t.dim, t.card));
                    cell(lcd, tone_text(side).as_str(), x + w - 42, y + 60, 36, Right, (t.dim, t.card));
                } else {
                    cell(lcd, hz.as_str(), x + 8, y + 28, 42, Left, (t.bg, t.text));
                    cell(lcd, shift(side), x + w - 28, y + 28, 18, Right, (t.bg, t.text));
                }
            }
            if v.has(TITLE | LIVE) {
                // The side's letter, on its own colour.
                let c = v.glow(k, if k == i { t.bg } else { t.text });
                let (bx, by) = if TALL { (x + 8, y + 33) } else { (x + 9, y + 38) };
                if TALL {
                    round(lcd, bx, by, 14, 13, c);
                    text(lcd, SIDES[k], bx + 4, by + 2, if k == i { t.text } else { t.bg });
                    cell(lcd, power(side), x + w - 32, by + 2, 24, Right, (t.bg, t.text));
                } else {
                    cell(lcd, SIDES[k], bx, by, 9, Mid, (if k == i { t.text } else { t.bg }, c));
                    cell(lcd, power(side), x + w - 34, by, 24, Right, (t.bg, t.text));
                }
            }
            if roll {
                reels(lcd, (mid, y + stripes + if TALL { 7 } else { 6 }), tape, turn(k));
            }
            if v.has(METER | LIVE) {
                vu(lcd, v, k, if TALL { (x + 7, y + 53, w - 14) } else { (x + 8, y + 50, w - 14) }, 1);
            }
        }
        if v.has(STATUS) {
            cell(lcd, what.as_str(), 4, H - 10, 42, Left, (sc, t.bg));
            cell(lcd, volt.as_str(), W - 28, H - 10, 24, Right, (vc, t.bg));
        }
        if v.has(METER) {
            cell(lcd, reading(&v.m).as_str(), W / 2 - 18, H - 10, 36, Mid, (t.text, t.bg));
        }
        return;
    }
    let side = &v.snap.sides[i];
    // The spine, then the tape and the meters under it.
    let spine = 21;
    let x = spine + 4;
    let w = W - x - 1;
    let (y, h, high) = if TALL { (2, 112, 49) } else { (2, 88, 22) };
    let (mid, stripes) = (x + w / 2, 19 + high);
    if v.has(BASE) {
        shell(lcd, (x, y, w, h), stripes, 19);
        fill(lcd, x + 8, y + 15, w - 16, 1, blend(t.text, t.bg, 4));
        for k in 0..11 {
            fill(lcd, mid - 38 - k / 3, y + h - 11 + k, 76 + k / 3 * 2, 1, t.bg);
        }
        // The spine's own stripes.
        for (k, c) in [t.accent, t.warn, t.ok].into_iter().enumerate() {
            fill(lcd, 0, 20 + 2 * k as i32, spine, 2, c);
        }
    }
    if v.has(TITLE | LIVE) {
        let c = v.glow(o, t.text);
        fill(lcd, 0, 0, spine, 20, c);
        big(lcd, SIDES[o], 3, 3, spine - 6, 13, 14, 3, Mid, (t.bg, c));
        let s = title(app, &v.snap, o);
        fill(lcd, 0, 26, 1, H - 26, c);
        turned(lcd, s.as_str(), 1, 26, H - 26, false, Mid, (t.bg, c));
        turned(lcd, under(v, o, &s).as_str(), 11, 26, H - 26, false, Mid, (if v.heard_on(o) { t.bg } else { blend(t.text, t.bg, 8) }, c));
    }
    if v.has(TITLE) {
        let c = (t.bg, t.text);
        cell(lcd, tag(&v.snap, i).as_str(), x + 9, y + 5, 30, Left, c);
        cell(lcd, mhz(side.hz, if TALL { 3 } else { 5 }).as_str(), x + w - if TALL { 51 } else { 63 }, y + 5, if TALL { 42 } else { 54 }, Right, c);
        let s = title(app, &v.snap, i);
        name(lcd, lines(s.as_str(), if TALL { 6 } else { 12 }, 999), (x + 8, y + 17, w - 16, high), 14, if TALL { 3 } else { 2 }, Mid, strip(i));
        let more = details(side);
        let more = more.as_str();
        cell(lcd, &more[..more.len().min(12)], mid - 37, y + h - 10, 74, Mid, (t.dim, t.bg));
    }
    if roll {
        reels(lcd, (mid, y + stripes + if TALL { 9 } else { 8 }), tape, turn(i));
    }
    let foot = if TALL { 119 } else { 95 };
    if v.has(METER | LIVE) {
        let k = v.m.side as usize & 1;
        vu(lcd, v, k, (x + 1, foot, if TALL { 104 } else { w }), 2);
        cell(lcd, reading(&v.m).as_str(), if TALL { x + 1 } else { mid - 18 }, H - 12, 36, if TALL { Left } else { Mid }, (t.text, t.bg));
    }
    if v.has(STATUS) {
        cell(lcd, volt.as_str(), W - 27, H - 12, 24, Right, (vc, t.bg));
        let (x, y) = if TALL { (x + 1, H - 24) } else { (x + 1, H - 12) };
        cell(lcd, what.as_str(), x, y, 42, Left, (sc, t.bg));
    }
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
