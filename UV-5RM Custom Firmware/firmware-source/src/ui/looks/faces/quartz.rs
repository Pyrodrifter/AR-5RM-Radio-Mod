// Quartz: a digital watch, with the segments that are off just showing.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = false;

/// One digit of 14 segments. A quarter of it is worked out and mirrored: which
/// segment a pixel is in follows from that and the quarter it is really in.
#[inline(never)]
fn digit(lcd: &mut impl Lcd, ch: u8, (x, y, w, h): (i32, i32, i32, i32), t: i32, all: bool, on: Rgb565) {
    let ch = ch.to_ascii_uppercase();
    let lit = CHARS.iter().position(|&c| c == ch).map_or(0, |k| SEGMENTS[k]);
    let (c, m) = ((w - t) / 2, (h - t) / 2);
    let bg = theme::t().bg;
    // Small digits are easier to read without the segments that are off, or gaps.
    let small = h < 20 && all;
    let off = if small { bg } else { blend(bg, theme::t().text, 2) };
    let end = if small { m } else { m - 1 };
    let area = Rectangle::new(Point::new(x, y), Size::new(w as u32, h as u32));
    let pixels = area.points().map(|p| {
        let (px, py) = (p.x - x, p.y - y);
        let (u, v) = (px.min(w - 1 - px), py.min(h - 1 - py));
        let (right, low) = ((px > u) as i32, (py > v) as i32);
        let (dx, dy) = (c - 2 - t, m - 3 - t);
        let k = if v < t && u > v {
            low
        } else if u < t && v > u && v < end {
            2 + low + 2 * right
        } else if v >= m && u > 0 && (!all || px != w / 2) {
            6 + right
        } else if u >= c && v > t && v < m - 1 {
            8 + low
        } else if u > t && u < c - 1 && v > t && v < m - 1 && ((u - t - 1) * dy - (v - t - 1) * dx).abs() * 2 <= dy * (t - 1).max(1) {
            10 + right + 2 * low
        } else {
            return bg;
        };
        if lit >> k & 1 != 0 {
            on
        } else if all || k < 8 {
            off
        } else {
            bg
        }
    });
    lcd.fill_contiguous(&area, pixels).ok();
}

/// A row of at least `least` digits; a point goes between two.
#[inline(never)]
fn digits(lcd: &mut impl Lcd, s: &str, (x, y, w, h): (i32, i32, i32, i32), least: i32, all: bool, on: Rgb565) {
    let bg = theme::t().bg;
    let n = (s.bytes().filter(|&b| b != b'.').count() as i32).max(least);
    let wide = (w - 3 * (n - 1)) / n;
    let t = if wide < 12 { 1 } else if wide < 14 || h < 20 { 2 } else { 3 };
    let mut at = x;
    let mut rest = s.bytes();
    for _ in 0..n {
        let mut ch = rest.next().unwrap_or(b' ');
        if ch == b'.' {
            // It needs a little more room.
            fill(lcd, at, y, 3, h, bg);
            fill(lcd, at - 1, y + h - t, t, t, on);
            at += 3;
            ch = rest.next().unwrap_or(b' ');
        }
        digit(lcd, ch, (at, y, wide, h), t, all, on);
        fill(lcd, at + wide, y, 3, h, bg);
        at += wide + 3;
    }
    fill(lcd, at, y, x + w + 3 - at, h, bg);
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    // The panel's height, and the rows on it: the frequency, the meter and the other side.
    let (panel, freq, bar, rest) = if TALL { (132, 94, 116, 128) } else { (100, 68, 89, 98) };
    if v.has(BASE) {
        fill(lcd, 0, 0, W, H, t.text);
        round(lcd, 3, 14, W - 6, panel, t.bg);
    }
    if v.has(STATUS) {
        // A colour behind what needs your attention.
        let (s, c) = state(app, &v.snap);
        let on = v.snap.is_transmitting || v.snap.key_locked || v.snap.vox;
        cell(lcd, s.as_str(), 6, 2, 42, Left, (t.bg, if on { c } else { t.text }));
        let (s, c) = volts(app, t.text);
        cell(lcd, s.as_str(), W - 30, 2, 24, Right, (t.bg, c));
    }
    if v.has(TITLE) {
        let c = ink(&v.snap);
        cell(lcd, SIDES[i], 9, 20, 8, Left, (t.text, t.bg));
        if side.channel.is_some() {
            digits(lcd, number(side).as_str(), (20, 18, 40, 13), 3, false, t.text);
        } else {
            fill(lcd, 20, 18, 43, 13, t.bg);
            text(lcd, "VFO", 20, 20, t.text);
        }
        let s = title(app, &v.snap, i);
        let w = W - 18;
        let [a, b] = lines(s.as_str(), if TALL { 5 } else { 10 }, if TALL { 66 } else { 80 });
        if TALL {
            digits(lcd, a, (9, 36, w, 26), 5, true, c);
            digits(lcd, b, (9, 65, w, 26), 5, true, c);
        } else {
            digits(lcd, a, (9, 35, w, if b.is_empty() { 30 } else { 14 }), 8, true, c);
            if !b.is_empty() {
                fill(lcd, 9, 49, w + 3, 2, t.bg);
                digits(lcd, b, (9, 51, w, 14), 8, true, c);
            }
        }
        digits(lcd, mhz(side.hz, 3).as_str(), (9, freq, if TALL { 90 } else { 96 }, 17), 6, false, t.text);
        cell(lcd, details(side).as_str(), 6, H - 12, W - 12, Mid, (t.bg, t.text));
    }
    if v.has(LIVE) {
        let s = if v.m.tx { "TX" } else if v.m.live { "RX" } else { "" };
        cell(lcd, s, W - if TALL { 56 } else { 60 }, 20, 12, Left, (if v.m.tx { t.alert } else { t.ok }, t.bg));
    }
    if v.has(METER) {
        cell(lcd, reading(&v.m).as_str(), W - 39, 20, 30, Right, (t.text, t.bg));
        let step = (W - 18) / LEVELS;
        for k in 0..LEVELS {
            let c = if k >= v.m.level as i32 { blend(t.bg, t.text, 2) } else if v.m.live { t.text } else { t.dim };
            fill(lcd, 10 + k * step, bar, step - 2, 6, c);
        }
    }
    other(lcd, app, v, 9, rest, W - 18, t.bg);
}

pub(super) const MENU: Menu = Menu { title: (0, 14), top: 19, row: 13, gap: 0, left: 12, right: 12, foot: 6, big: false, wheel: false, round: true, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(lcd: &mut impl Lcd) {
    let t = theme::t();
    fill(lcd, 0, 14, W, H - 14, t.text);
    round(lcd, 3, 15, W - 6, H - 18, t.bg);
}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.text);
    (t.bg, t.bg, t.text)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    let c = if away == Some(0) { (t.bg, t.bg, t.text) } else { (t.text, t.dim, t.bg) };
    fill(lcd, 7, y, W - 14, MENU.row, c.2);
    c
}
