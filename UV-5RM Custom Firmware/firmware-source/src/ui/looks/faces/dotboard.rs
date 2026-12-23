// Dotboard: the sign on the front of a bus. Its lines are the small letters, a lamp a pixel.

use embedded_graphics::image::GetPixel;

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

/// A line of lamps from edge to edge, 30 pixels high; a long one gets smaller lamps.
#[inline(never)]
fn lamps(lcd: &mut impl Lcd, s: &str, y: i32, ink: Rgb565) {
    let t = theme::t();
    let n = s.len() as i32 * 6 - 1;
    let pitch = if n * 3 <= W - 4 { 3 } else { 2 };
    let (cols, rows) = ((W - 4) / pitch, 30 / pitch);
    let (left, top) = ((cols - n) / 2, (rows - 9) / 2);
    let pixels = (0..30).flat_map(|y| (0..W - 4).map(move |x| (x, y))).map(|(x, y)| {
        // Between two lamps. Small ones that are lit touch, or they would be too dim.
        let gap = x % pitch == pitch - 1 || y % pitch == pitch - 1;
        let (x, y) = (x / pitch - left, y / pitch - top);
        let b = if x >= 0 && (0..10).contains(&y) { s.as_bytes().get(x as usize / 6).copied().unwrap_or(b' ') } else { b' ' };
        let k = b.wrapping_sub(b' ') as i32;
        let lit = FONT_6X10.image.pixel(Point::new(k % 16 * 6 + x.max(0) % 6, k / 16 * 10 + y.clamp(0, 9)));
        if lit == Some(embedded_graphics::pixelcolor::BinaryColor::On) {
            if gap && pitch == 3 { t.bg } else { ink }
        } else if gap {
            t.bg
        } else {
            t.card_hi
        }
    });
    lcd.fill_contiguous(&Rectangle::new(Point::new(2, y), Size::new(W as u32 - 4, 30)), pixels).ok();
}

/// The words of `s` that fit in `n` letters.
fn fit(s: &str, n: usize) -> &str {
    let end = (0..=s.len().min(n)).rfind(|&k| k == s.len() || s.as_bytes()[k] == b' ');
    &s[..end.unwrap_or(0)]
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    let info = if TALL { 101 } else { 95 };
    if v.has(BASE) {
        round(lcd, 3, 1, 38, 13, t.text);
        fill(lcd, 0, 16, W, 2, t.line);
        fill(lcd, 0, 80, W, 2, t.line);
        fill(lcd, 4, info + if TALL { 26 } else { 13 }, W - 8, 1, t.line);
        if TALL {
            text(lcd, "NEXT STOP", 4, 131, t.accent);
        }
    }
    if v.has(STATUS) {
        cell(lcd, tag(&v.snap, i).as_str(), 7, 3, 30, Left, (t.bg, t.text));
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), 48, 3, 44, Left, (c, t.bg));
        let (s, c) = volts(app, t.text);
        cell(lcd, s.as_str(), W - 32, 3, 28, Right, (c, t.bg));
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        let [a, b] = lines(s.as_str(), if TALL { 7 } else { 8 }, if TALL { 80 } else { W });
        let (hz, more) = (mhz(side.hz, 3), details(side));
        let typing = typing(&v.snap);
        let color = if typing { t.text } else { t.accent };
        // Under a short name the frequency, and under a frequency how it is sent.
        let below = if !b.is_empty() || typing { b } else if a == hz.as_str() { fit(more.as_str(), if TALL { 7 } else { 8 }) } else { hz.as_str() };
        lamps(lcd, a, 19, color);
        lamps(lcd, below, 49, color);
        // Under a name on two lines there is no room for it, so it goes here.
        let hz = if b.is_empty() { "" } else { hz.as_str() };
        if TALL {
            cell(lcd, hz, W - 46, info, 42, Right, (t.dim, t.bg));
            cell(lcd, more.as_str(), 4, info + 12, W - 8, Left, (t.dim, t.bg));
        } else {
            let mut s: TextBuf<24> = TextBuf::new();
            s.write_str(hz).ok();
            s.write_str(if b.is_empty() { "" } else { " " }).ok();
            s.write_str(more.as_str()).ok();
            cell(lcd, fit(s.as_str(), 19), 42, info, 114, Right, (t.dim, t.bg));
        }
    }
    if v.has(METER) {
        cell(lcd, reading(&v.m).as_str(), 4, info, 36, Left, (t.accent, t.bg));
        let lit = if v.m.tx { t.alert } else if v.m.live { t.accent } else { t.dim };
        for k in 0..(W - 8) / 3 {
            let on = k * LEVELS < v.m.level as i32 * ((W - 8) / 3);
            let c = if !on { t.card_hi } else if v.m.live && k * LEVELS >= 9 * ((W - 8) / 3) { t.alert } else { lit };
            for r in 0..if TALL { 5 } else { 3 } {
                fill(lcd, 4 + k * 3, 84 + r * 3, 2, 2, c);
            }
        }
    }
    other(lcd, app, v, 4, H - 17, W - 8, t.bg);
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
