// Dotboard: the sign on a bus. The channel's number is the line's, its name where that goes,
// all in lamps; the other side is the next stop. With dual watch on it is the board at the
// stop, with a line for each side.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

/// Two lines of small letters in lamps, `pitch` pixels from one to the next, on a panel of them.
#[inline(never)]
fn lamps(lcd: &mut impl Lcd, [a, b]: [&str; 2], (x0, y0, w, h): (i32, i32, i32, i32), pitch: i32, mid: bool, ink: Rgb565) {
    let t = theme::t();
    let (cols, rows) = (w / pitch, h / pitch);
    let high = if b.is_empty() { 9 } else { 19 };
    let top = (rows - high) / 2;
    let area = Rectangle::new(Point::new(x0, y0), Size::new(w as u32, h as u32));
    let pixels = area.points().map(|p| {
        let (x, y) = (p.x - x0, p.y - y0);
        // Between two lamps. Small ones that are lit touch, or they would be too dim.
        let gap = x % pitch == pitch - 1 || y % pitch == pitch - 1;
        let (x, mut y) = (x / pitch, y / pitch - top);
        let s = if y >= 10 && !b.is_empty() { y -= 10; b } else { a };
        let x = x - if mid { (cols - s.len() as i32 * 6 + 1) / 2 } else { 1 };
        let c = if x >= 0 && (0..10).contains(&y) { s.as_bytes().get(x as usize / 6).copied().unwrap_or(b' ') } else { b' ' };
        if FONT_6X10.lit(c, x.max(0) % 6, y.clamp(0, 9)) {
            if gap && pitch > 2 { t.bg } else { ink }
        } else if gap || p.x - x0 >= cols * pitch || p.y - y0 >= rows * pitch {
            t.bg
        } else {
            t.card_hi
        }
    });
    lcd.fill_contiguous(&area, pixels).ok();
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    if v.dual() {
        let h = if TALL { 70 } else { 56 };
        for k in 0..2 {
            let y = k as i32 * (h + 2);
            let side = &v.snap.sides[k];
            if v.has(TITLE | LIVE) {
                let s = title(app, &v.snap, k);
                let c = v.glow(k, if k == i && typing(&v.snap) { t.text } else { t.accent });
                // The line's number on a plate, the name beside or below it.
                let plate = if v.m.live && c != t.accent || k == i { t.text } else { t.dim };
                fill(lcd, 0, y, if TALL { W } else { 40 }, 16, t.bg);
                round(lcd, 0, y + 1, 40, 14, plate);
                cell(lcd, tag(&v.snap, k).as_str(), 5, y + 3, 30, Left, (t.bg, plate));
                let mut row = details(side);
                if TALL {
                    cell(lcd, row.as_str(), 46, y + 3, W - 46, Left, (t.dim, t.bg));
                    lamps(lcd, lines(s.as_str(), 10, 100), (0, y + 17, W, 42), 2, true, c);
                } else {
                    row = under(v, k, &s);
                    cell(lcd, row.as_str(), 0, y + 18, 42, Left, (t.dim, t.bg));
                    cell(lcd, power(side), 0, y + 28, 24, Left, (t.dim, t.bg));
                    cell(lcd, shift(side), 26, y + 28, 18, Left, (t.dim, t.bg));
                    cell(lcd, tone_text(side).as_str(), 0, y + 38, 36, Left, (t.dim, t.bg));
                    lamps(lcd, lines(s.as_str(), 9, 100), (46, y + 1, W - 46, 46), 2, true, c);
                }
            }
            if v.has(TITLE | LIVE | METER) {
                bulbs(lcd, v, k, 0, y + h - if TALL { 9 } else { 7 }, W, 2);
            }
        }
        if v.has(STATUS) {
            let (s, c) = state(app, &v.snap);
            cell(lcd, s.as_str(), 2, H - 11, if TALL { 42 } else { 60 }, Left, (c, t.bg));
            let (s, c) = volts(app, t.text);
            cell(lcd, s.as_str(), W - 26, H - 11, 24, Right, (c, t.bg));
        }
        if v.has(METER) {
            cell(lcd, reading(&v.m).as_str(), W / 2 - 15, H - 11, if TALL { 30 } else { 36 }, Mid, (t.accent, t.bg));
        }
        return;
    }
    let side = &v.snap.sides[i];
    // The line's number and the name, the row under them, the meter, and the next stop.
    let (sign, freq, meter, next) = if TALL { (50, 53, 88, 105) } else { (50, 52, 85, 97) };
    if v.has(BASE) {
        fill(lcd, 0, next - 4, W, 2, t.line);
    }
    if v.has(TITLE) {
        let typing = typing(&v.snap);
        let ink = if typing { t.text } else { t.accent };
        let s = title(app, &v.snap, i);
        let n = number(side);
        let n = n.as_str();
        // Two digits are enough for the first 99 channels.
        let n = n.strip_prefix('0').unwrap_or(n);
        let wide = if n.len() == 2 && !TALL { 4 } else { 3 };
        let w = if TALL { 40 } else { 56 };
        lamps(lcd, [n, ""], (2, 0, w - 2, sign), if TALL && n.len() == 3 { 2 } else { wide }, true, t.text);
        fill(lcd, w, 0, 2, sign, t.line);
        // The name, or for a frequency where it is.
        let hz = mhz(side.hz, 3);
        let two = if s == hz { [&hz.as_str()[..4], &hz.as_str()[4..]] } else { lines(s.as_str(), if TALL { 7 } else { 8 }, 80) };
        lamps(lcd, two, (w + 2, 0, W - w - 2, sign), 2, true, ink);
        let more = details(side);
        let row = if s == hz { fit(more.as_str(), if TALL { 7 } else { 8 }) } else { hz.as_str() };
        lamps(lcd, [row, ""], (0, freq, W, 30), 3, true, ink);
        // The tone and the rest of it, next to the signal.
        let tone = tone_text(side);
        cell(lcd, tone.as_str(), W - 36, H - 10, 36, Right, (t.dim, t.bg));
        cell(lcd, power(side), W - 66, H - 10, 24, Left, (t.dim, t.bg));
    }
    if v.has(METER | LIVE) {
        bulbs(lcd, v, i, 0, meter, W, if TALL { 4 } else { 2 });
    }
    if v.has(TITLE | LIVE) {
        let s = title(app, &v.snap, o);
        let mut row = Str::new();
        let c = v.glow(o, blend(t.accent, t.card_hi, 6));
        if TALL {
            lamps(lcd, ["NEXT STOP", s.as_str()], (0, next, W, 42), 2, true, c);
        } else {
            row.write_str(SIDES[o]).ok();
            row.write_str(" ").ok();
            row.write_str(s.as_str()).ok();
            lamps(lcd, [row.as_str(), ""], (0, next, W, 20), 2, true, c);
        }
    }
    if v.has(STATUS) {
        let (s, c) = volts(app, t.text);
        cell(lcd, s.as_str(), 0, H - 10, 24, Left, (c, t.bg));
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), 28, H - 10, if TALL { 30 } else { 60 }, Left, (c, t.bg));
    }
}

/// A side's signal, `rows` rows of lamps.
fn bulbs(lcd: &mut impl Lcd, v: &View, k: usize, x: i32, y: i32, w: i32, rows: i32) {
    let t = theme::t();
    let (n, level) = (w / 3, v.level(k));
    let lit = if v.m.live { v.glow(k, t.dim) } else { t.dim };
    for q in 0..n {
        let c = if q * LEVELS >= level * n { t.card_hi } else if v.heard_on(k) && q * LEVELS >= 9 * n { t.alert } else { lit };
        for r in 0..rows {
            fill(lcd, x + q * 3, y + r * 3, 2, 2, c);
        }
    }
}

/// The words of `s` that fit in `n` letters.
fn fit(s: &str, n: usize) -> &str {
    let end = (0..=s.len().min(n)).rfind(|&k| k == s.len() || s.as_bytes()[k] == b' ');
    &s[..end.unwrap_or(0)]
}

pub(super) const MENU: Menu = Menu { title: (0, 14), top: 18, row: 14, gap: 1, left: 8, right: 6, foot: 0, big: false, wheel: false, round: false, edge: (0, 2, 0, 2) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, n: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    round(lcd, 3, 0, n * 7 + 9, 14, t.text);
    fill(lcd, 0, 15, W, 2, t.line);
    (t.bg, t.dim, t.text)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    if away == Some(0) {
        fill(lcd, 2, y, W - 4, 13, t.accent);
        return (t.bg, t.bg, t.accent);
    }
    // A row of lamps that are off.
    for x in 1..W / 3 - 1 {
        fill(lcd, x * 3, y + 12, 2, 2, t.card_hi);
    }
    (t.accent, t.dim, t.bg)
}
