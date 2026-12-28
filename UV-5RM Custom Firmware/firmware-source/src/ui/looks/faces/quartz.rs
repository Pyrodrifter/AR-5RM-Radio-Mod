// Quartz: a digital watch with three windows. A dial for the signal, a small one for the other
// side, and your channel in the large one; the segments that are off just show. With dual watch
// on it has two equal ones.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = false;

/// One digit of seven segments. A quarter of it is worked out and mirrored: which
/// segment a pixel is in follows from that and the quarter it is really in.
#[inline(never)]
fn digit(lcd: &mut impl Lcd, ch: u8, (x, y, w, h): (i32, i32, i32, i32), t: i32, on: Rgb565) {
    let lit = CHARS.iter().position(|&c| c == ch).map_or(0, |k| SEGMENTS[k]);
    let (c, m) = ((w - t) / 2, (h - t) / 2);
    let bg = theme::t().bg;
    // Small digits are easier to read without the segments that are off, or gaps.
    let small = h < 20;
    let off = if small { bg } else { blend(bg, theme::t().text, 2) };
    let end = if small { m } else { m - 1 };
    let area = Rectangle::new(Point::new(x, y), Size::new(w as u32, h as u32));
    let pixels = area.points().map(|p| {
        let (px, py) = (p.x - x, p.y - y);
        let (u, v) = (px.min(w - 1 - px), py.min(h - 1 - py));
        let (right, low) = ((px > u) as i32, (py > v) as i32);
        let k = if v < t && u > v {
            low
        } else if u < t && v > u && v < end {
            2 + low + 2 * right
        } else if v >= m && u > 0 {
            6 + (px > c) as i32
        } else {
            return bg;
        };
        if lit >> k & 1 != 0 { on } else { off }
    });
    lcd.fill_contiguous(&area, pixels).ok();
}

/// A frequency in digits; its point goes between two.
#[inline(never)]
fn digits(lcd: &mut impl Lcd, s: &str, (x, y, w, h): (i32, i32, i32, i32), on: Rgb565) {
    let bg = theme::t().bg;
    let n = s.bytes().filter(|&b| b != b'.').count() as i32;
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
        digit(lcd, ch, (at, y, wide, h), t, on);
        fill(lcd, at + wide, y, 3, h, bg);
        at += wide + 3;
    }
    fill(lcd, at, y, x + w + 3 - at, h, bg);
}

/// The dial: twelve blocks around the reading, as many of them lit as the signal has.
#[inline(never)]
fn dial(lcd: &mut impl Lcd, v: &View, (cx, cy, r): (i32, i32, i32)) {
    let t = theme::t();
    const AT: [(i32, i32); 12] = [
        (-8, 14), (-14, 8), (-16, 0), (-14, -8), (-8, -14), (0, -16), (8, -14), (14, -8), (16, 0), (14, 8), (8, 14), (0, 16),
    ];
    for (k, (x, y)) in AT.into_iter().enumerate() {
        let on = v.m.level as i32 * 12 > k as i32 * LEVELS;
        let c = if !on { blend(t.bg, t.text, 2) } else { v.glow(v.m.side as usize & 1, if v.m.live { t.text } else { t.dim }) };
        fill(lcd, cx + x * (r - 5) / 16 - 2, cy + y * (r - 5) / 16 - 2, 5, 5, c);
    }
    let s = reading(&v.m);
    let s = s.as_str();
    let (a, b) = match s.bytes().position(|b| b == b'+') {
        Some(k) => s.split_at(k),
        None => (s, ""),
    };
    let dy = if b.is_empty() { 5 } else { 0 };
    fill(lcd, cx - 9, cy - 10, 18, 20, t.bg);
    cell(lcd, a, cx - 9, cy - 10 + dy, 19, Mid, (t.text, t.bg));
    if !b.is_empty() {
        cell(lcd, b, cx - 9, cy, 19, Mid, (t.text, t.bg));
    }
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    let (what, sc) = state(app, &v.snap);
    let (volt, vc) = volts(app, t.text);
    // What is printed on the watch, around its windows: the state and the battery.
    let print = |lcd: &mut _, (x, y, w): (i32, i32, i32)| {
        // A colour behind what needs your attention.
        cell(lcd, what.as_str(), x, y, 42, Left, (t.bg, if urgent(&v.snap) { sc } else { t.text }));
        cell(lcd, volt.as_str(), x + w - 24, y, 24, Right, (t.bg, vc));
    };
    if v.has(BASE) {
        fill(lcd, 0, 0, W, H, t.text);
    }
    if v.dual() {
        // Two windows of the same size.
        let h = if TALL { 72 } else { 57 };
        for k in 0..2 {
            let side = &v.snap.sides[k];
            let y = 1 + k as i32 * (h + 2);
            if v.has(BASE) {
                round(lcd, 2, y, W - 4, h, t.bg);
            }
            if v.has(TITLE | LIVE) {
                let c = v.glow(k, t.text);
                let s = title(app, &v.snap, k);
                let on = k == i;
                fill(lcd, 6, y + 3, 11, 12, if on { t.text } else { t.bg });
                text(lcd, SIDES[k], 9, y + 4, if on { t.bg } else { t.text });
                let named = s != tuned(app, v, k);
                let n = number(side);
                big(lcd, if named { s.as_str() } else { n.as_str() }, 21, y + 3, W - 28, 10, 13, 2, Left, (if on { ink(&v.snap) } else { t.text }, t.bg));
                let (w, dy) = if TALL { (W - 21, 20) } else { (108, 20) };
                digits(lcd, tuned(app, v, k).as_str(), (8, y + dy, w, 27), c);
                let tone = tone_text(side);
                if TALL {
                    cell(lcd, power(side), 8, y + 51, 24, Left, (t.text, t.bg));
                    cell(lcd, shift(side), 44, y + 51, 18, Left, (t.text, t.bg));
                    cell(lcd, tone.as_str(), W - 44, y + 51, 36, Right, (t.text, t.bg));
                } else {
                    cell(lcd, power(side), W - 32, y + 19, 24, Right, (t.text, t.bg));
                    cell(lcd, shift(side), W - 32, y + 29, 24, Right, (t.text, t.bg));
                    cell(lcd, tone.as_str(), W - 44, y + 39, 36, Right, (t.text, t.bg));
                }
            }
            if v.has(METER | LIVE) {
                let step = (W - 14) / LEVELS;
                for q in 0..LEVELS {
                    let c = if q >= v.level(k) { blend(t.bg, t.text, 2) } else if v.m.live { v.glow(k, t.text) } else { t.dim };
                    fill(lcd, 8 + q * step, y + h - 7, step - 2, 4, c);
                }
            }
        }
        if v.has(STATUS) {
            print(lcd, (4, H - 11, W - 8));
        }
        return;
    }
    let side = &v.snap.sides[i];
    // The dial, the other side's window, and yours.
    let (at, (x, w, h), (y, high)) = if TALL { ((27, 28, 25), (56, 69, 41), (57, 99)) } else { ((26, 26, 24), (54, 103, 33), (52, 73)) };
    if v.has(BASE) {
        disc(lcd, at.0, at.1, at.2, t.bg);
        round(lcd, x, 2, w, h, t.bg);
        round(lcd, 3, y, W - 6, high, t.bg);
    }
    if v.has(METER | LIVE) {
        dial(lcd, v, at);
    }
    if v.has(STATUS) {
        print(lcd, (x + 1, h + if TALL { 5 } else { 4 }, w - 2));
    }
    if v.has(TITLE | LIVE) {
        let s = title(app, &v.snap, o);
        let c = v.glow(o, t.text);
        let hz = mhz(v.snap.sides[o].hz, 3);
        let mut a = Str::new();
        a.write_str(SIDES[o]).ok();
        a.write_str(" ").ok();
        a.write_str(if s == hz { "VFO" } else { s.as_str() }).ok();
        let a = a.as_str();
        // A long name goes on in the second line.
        let [a, b] = if TALL { lines(a, 10, 999) } else { [a, ""] };
        cell(lcd, a, x + 5, 5, w - 9, Left, (c, t.bg));
        if TALL {
            cell(lcd, b, x + 5, 14, w - 9, Left, (c, t.bg));
        }
        digits(lcd, hz.as_str(), (x + 5, h - if TALL { 16 } else { 15 }, w - 15, 13), c);
    }
    if v.has(TITLE | LIVE) {
        let s = title(app, &v.snap, i);
        let c = ink(&v.snap);
        let hz = tuned(app, v, i);
        let w = W - 21;
        // The name, or for a frequency where it is.
        let n = number(side);
        let s = if s == hz { &n } else { &s };
        let below = if TALL {
            let mut two = lines(s.as_str(), 8, 999);
            if two[0].len() > 8 {
                two = s.as_str().split_at(6).into();
            }
            for (q, a) in two.into_iter().enumerate() {
                blocks(lcd, a, 10, y + 4 + q as i32 * 23, W - 18, (2, 2), Left, (c, t.bg));
            }
            51
        } else {
            blocks(lcd, s.as_str(), 8, y + 4, W - 16, (2, 2), Left, (c, t.bg));
            27
        };
        digits(lcd, hz.as_str(), (10, y + below, w, if TALL { 31 } else { 29 }), v.glow(i, c));
        cell(lcd, details(side).as_str(), 9, y + high - 13, W - 18, if TALL { Mid } else { Left }, (t.text, t.bg));
        if !TALL {
            cell(lcd, tag(&v.snap, i).as_str(), W - 41, y + high - 13, 30, Right, (t.text, t.bg));
        }
    }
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
