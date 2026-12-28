// Boarding: a boarding pass. What is torn off on the right is the other side, printed the way
// those are, and the bar code gets printed as far as the signal goes. With dual watch on
// you hold two of them.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

/// A bar code across a strip or down it, in ink as far as `on` of `of`.
#[inline(never)]
fn code(lcd: &mut impl Lcd, (x, y, long, thick): (i32, i32, i32, i32), down: bool, (on, of): (i32, i32)) {
    let t = theme::t();
    let (mut at, mut k) = (0, 0);
    while at < long - 3 {
        let w = 1 + k * 7 % 5 % 3;
        let c = if at * of < long * on { t.bg } else { blend(t.text, t.bg, 4) };
        if down { fill(lcd, x, y + long - at - w, thick, w, c) } else { fill(lcd, x + at, y, w, thick, c) }
        at += w + 1 + k * 3 % 7 % 2;
        k += 1;
    }
}

/// The paper with its coloured head.
#[inline(never)]
fn ticket(lcd: &mut impl Lcd, (x, y, w, h): (i32, i32, i32, i32), base: bool, head: Rgb565) {
    if base {
        round(lcd, x, y, w, h, theme::t().text);
    }
    for (k, inset) in [4, 2, 1, 1].into_iter().enumerate() {
        fill(lcd, x + inset, y + k as i32, w - 2 * inset, 1, head);
    }
    fill(lcd, x, y + 4, w, 11, head);
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    let (paper, ink, small) = (t.text, t.bg, blend(t.text, t.bg, 10));
    let (what, sc) = state(app, &v.snap);
    // On a coloured strip while something is being typed.
    let strip = if typing(&v.snap) { t.warn } else { paper };
    if v.dual() {
        for k in 0..2 {
            let side = &v.snap.sides[k];
            let (x, y, w, h) = if TALL { (3, 2 + 79 * k as i32, W - 6, 77) } else { (2 + 79 * k as i32, 2, 77, H - 4) };
            let c = v.glow(k, if k == i { t.accent } else { t.dim });
            if v.has(BASE | LIVE | STATUS | TITLE) {
                if v.has(BASE | LIVE) {
                    ticket(lcd, (x, y, w, h), v.has(BASE), c);
                }
                cell(lcd, tag(&v.snap, k).as_str(), x + 6, y + 3, 30, Left, (t.bg, c));
                // Your side's has the state, the other the battery.
                let (s, sc) = if k == i { (what, sc) } else { volts(app, c) };
                let on = k != i || v.snap.key_locked && !v.m.tx;
                cell(lcd, s.as_str(), x + w - if TALL { 48 } else { 37 }, y + 3, if TALL { 42 } else { 32 }, Right, (t.bg, if on { sc } else { c }));
            }
            if v.has(TITLE) {
                let s = title(app, &v.snap, k);
                let strip = if k == i { strip } else { paper };
                if TALL {
                    big(lcd, s.as_str(), x + 6, y + 19, w - 12, 13, 17, 3, Left, (ink, strip));
                    cell(lcd, under(v, k, &s).as_str(), x + 6, y + 41, 42, Left, (ink, paper));
                    let more = details(side);
                    let more = more.as_str();
                    // Without the power where it is too long.
                    let more = if more.len() > 11 { more.split_once(' ').map_or(more, |(_, b)| b) } else { more };
                    cell(lcd, more, x + 51, y + 41, 68, Right, (small, paper));
                } else {
                    name(lcd, lines(s.as_str(), 6, 66), (x + 5, y + 19, w - 9, 37), 11, 2, Left, (ink, strip));
                    cell(lcd, under(v, k, &s).as_str(), x + 6, y + 62, 42, Left, (ink, paper));
                    cell(lcd, power(side), x + w - 28, y + h - 12, 24, Right, (small, paper));
                    cell(lcd, shift(side), x + 6, y + 73, 18, Left, (small, paper));
                    cell(lcd, tone_text(side).as_str(), x + w - 40, y + 73, 36, Right, (small, paper));
                }
            }
            if v.has(METER | LIVE) {
                let high = if TALL { 17 } else { 24 };
                code(lcd, (x + 6, y + h - high - if TALL { 4 } else { 13 }, w - 12, high), false, (v.level(k), LEVELS));
                if !TALL {
                    let s = if v.m.side as usize == k { reading(&v.m) } else { Str::new() };
                    cell(lcd, s.as_str(), x + 6, y + h - 12, 36, Left, (small, paper));
                }
            }
        }
        return;
    }
    let side = &v.snap.sides[i];
    // The pass, and what is torn off it.
    let (main, stub) = if TALL { ((2, 2, 91, H - 4), (98, 2, 28, H - 4)) } else { ((2, 2, 115, H - 4), (122, 2, 36, H - 4)) };
    let (x, y, w, h) = main;
    let bars = x + w - 17;
    if v.has(BASE | LIVE) {
        ticket(lcd, main, v.has(BASE), v.glow(i, t.accent));
        ticket(lcd, stub, v.has(BASE), v.glow(o, t.dim));
    }
    if v.has(BASE) {
        // Where it was torn: the edges are ragged.
        for y in 5..H / 5 - 1 {
            fill(lcd, x + w - 1, y * 5, 1, 2, t.bg);
            fill(lcd, stub.0, y * 5 + 2, 1, 2, t.bg);
        }
    }
    if v.has(STATUS | LIVE) {
        let c = v.glow(i, t.accent);
        let (volt, vc) = volts(app, c);
        cell(lcd, what.as_str(), x + 6, y + 3, 42, Left, (t.bg, if v.snap.key_locked && !v.m.tx { sc } else { c }));
        cell(lcd, volt.as_str(), x + w - 30, y + 3, 24, Right, (t.bg, vc));
    }
    // The rows of the fields: a small heading and what is in it.
    let rows = if TALL { [76, 100, 124] } else { [60, 82, 104] };
    let (a, b) = (x + if TALL { 5 } else { 7 }, x + if TALL { 42 } else { 54 });
    if v.has(BASE) {
        for (x, k, s) in [(a, 0, "FROM"), (a, 1, "SEAT"), (b, 1, "CLASS"), (a, 2, "GATE")] {
            text(lcd, s, x, rows[k], small);
        }
        text(lcd, "TO", if TALL { a } else { b }, rows[0] + if TALL { 11 } else { 0 }, small);
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        let nw = bars - a - 3;
        name(lcd, lines(s.as_str(), if TALL { 6 } else { 7 }, nw), (a, 21, nw, if TALL { 50 } else { 36 }), 15, 3, Left, (ink, strip));
        let (from, to) = (mhz(side.tx_hz, 3), mhz(app.side_freq_hz(i), 3));
        if TALL {
            cell(lcd, from.as_str(), a + 25, rows[0], 42, Left, (ink, paper));
            cell(lcd, to.as_str(), a + 25, rows[0] + 11, 42, Left, (ink, paper));
        } else {
            cell(lcd, from.as_str(), a, rows[0] + 10, 42, Left, (ink, paper));
            cell(lcd, to.as_str(), b, rows[0] + 10, 42, Left, (ink, paper));
        }
        cell(lcd, number(side).as_str(), a, rows[1] + 10, 24, Left, (ink, paper));
        cell(lcd, power(side), b, rows[1] + 10, 24, Left, (ink, paper));
        let mut s = tone_text(side);
        if s.as_str().is_empty() {
            s.write_str("OPEN").ok();
        }
        cell(lcd, s.as_str(), a, rows[2] + 10, 36, Left, (ink, paper));
        cell(lcd, shift(side), a + 30, rows[2], 18, Left, (ink, paper));
    }
    if v.has(METER | LIVE) {
        code(lcd, (bars, 22, h - 28, 12), true, (v.level(i), LEVELS));
        let (x, y) = if TALL { (a, rows[2] + 22) } else { (b + 3, rows[2] + 10) };
        cell(lcd, reading(&v.m).as_str(), x, y, 36, Left, (small, paper));
    }
    // The stub: printed up the paper.
    let (x, y, w, h) = stub;
    if v.has(TITLE | LIVE) {
        let c = v.glow(o, t.dim);
        let s = title(app, &v.snap, o);
        cell(lcd, SIDES[o], x + w / 2 - 3, y + 3, 6, Mid, (t.bg, c));
        let under = under(v, o, &s);
        if TALL || s.as_str().len() > 8 {
            turned(lcd, s.as_str(), x + if TALL { 3 } else { 6 }, y + 20, h - 26, true, Left, (ink, paper));
            if !TALL {
                fill(lcd, x + 2, y + 20, 4, h - 26, paper);
                fill(lcd, x + 16, y + 20, 5, h - 26, paper);
            }
        } else {
            turned2(lcd, s.as_str(), x + 2, y + 20, h - 26, (ink, paper));
        }
        turned(lcd, under.as_str(), x + if TALL { 15 } else { 23 }, y + 20, h - 26, true, Left, (small, paper));
    }
}

/// Small letters up the paper, twice as large.
#[inline(never)]
fn turned2(lcd: &mut impl Lcd, s: &str, x: i32, y: i32, h: i32, (ink, bg): (Rgb565, Rgb565)) {
    let area = Rectangle::new(Point::new(x, y), Size::new(20, h as u32));
    let pixels = area.points().map(|p| {
        let (along, down) = ((y + h - 1 - p.y) / 2, (p.x - x) / 2);
        let b = s.as_bytes().get(along as usize / 6).copied().unwrap_or(b' ');
        if FONT_6X10.lit(b, along % 6, down) { ink } else { bg }
    });
    lcd.fill_contiguous(&area, pixels).ok();
}

pub(super) const MENU: Menu = Menu { title: (3, 16), top: 22, row: 14, gap: 1, left: 13, right: 13, foot: 6, big: false, wheel: false, round: true, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(lcd: &mut impl Lcd) {
    round(lcd, 4, 10, W - 8, H - 14, theme::t().text);
}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, 8, t.bg);
    round(lcd, 4, 3, W - 8, 16, t.accent);
    fill(lcd, 4, 12, W - 8, 7, t.accent);
    (t.bg, t.bg, t.accent)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    let small = blend(t.text, t.bg, 10);
    let c = if away == Some(0) { (t.text, t.text, t.bg) } else { (t.bg, small, t.text) };
    fill(lcd, 7, y, W - 14, MENU.row, t.text);
    fill(lcd, 7, y, W - 14, 13, c.2);
    if away.is_some_and(|k| k != 0) {
        for x in 2..W / 5 - 1 {
            fill(lcd, x * 5, y + 13, 3, 1, small);
        }
    }
    c
}
