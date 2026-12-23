// Nixie: the frequency in glowing tubes.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    let (w, h) = if TALL { (34, 45) } else { (22, 55) };
    // Where a tube stands: six in a row, or two rows of three.
    let place = |k: i32| if TALL { (8 + k % 3 * 39, 15 + k / 3 * 47) } else { (5 + k * 24 + if k > 2 { 8 } else { 0 }, 16) };
    let below = if TALL { 110 } else { 75 };
    if v.has(BASE) {
        for k in 0..6 {
            let (x, y) = place(k);
            round(lcd, x, y, w, h, t.line);
            round(lcd, x + 1, y + 1, w - 2, h - 2, t.card);
            fill(lcd, x + 2, y + h - 4, w - 4, 4, t.line);
            fill(lcd, x + 3, y + 7, 1, h - 20, t.card_hi);
        }
        let (x, y) = if TALL { (121, 52) } else { (76, 64) };
        fill(lcd, x, y, 4, 4, t.text);
    }
    if v.has(STATUS) {
        cell(lcd, tag(&v.snap, i).as_str(), 5, 3, 36, Left, (t.accent, t.bg));
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), 46, 3, 42, Left, (c, t.bg));
        let (s, c) = volts(app, t.dim);
        cell(lcd, s.as_str(), W - 35, 3, 30, Right, (c, t.bg));
    }
    let typed = v.snap.freq_input_len > 0;
    if v.has(TITLE | LIVE) {
        let s = if typed { title(app, &v.snap, i) } else { mhz(side.hz, 3) };
        let glow = if v.m.tx { t.alert } else { t.accent };
        // From the last digit back, as a low frequency has fewer.
        let mut digits = s.as_str().bytes().rev().filter(|&b| b != b'.');
        for k in (0..6).rev() {
            let (x, y) = place(k);
            let ch = digits.next().unwrap_or(b' ');
            if ch == b' ' {
                fill(lcd, x + 4, y + 6, w - 7, h - 13, t.card);
                continue;
            }
            // A white hot wire, and the light around it.
            glyph(lcd, ch, x + 4, y + 6, w - 7, h - 13, 6, |far, _, _| {
                if far < 150 {
                    t.text
                } else if far < 460 {
                    glow
                } else {
                    blend(t.card, glow, (3136 - far).max(0) * 5 / 2676 * 2)
                }
            });
        }
    }
    if v.has(TITLE) {
        let (s, more) = (title(app, &v.snap, i), details(side));
        // On a frequency the tubes say it all.
        let named = !typed && s.as_str() != mhz(side.hz, 3).as_str();
        let s = if named { s.as_str() } else if typed { "TYPING" } else { "VFO" };
        big(lcd, s, 5, below, W - 10, 13, if TALL { 14 } else { 16 }, 2, Mid, (ink(&v.snap), t.bg));
        if TALL {
            cell(lcd, more.as_str(), 5, below + 17, 78, Left, (t.dim, t.bg));
        } else {
            cell(lcd, more.as_str(), 5, 100, 104, Left, (t.dim, t.bg));
        }
    }
    if v.has(METER) {
        let y = if TALL { below + 17 } else { 100 };
        cell(lcd, reading(&v.m).as_str(), W - 41, y, 36, Right, (t.text, t.bg));
        let (n, wide) = if TALL { (24, 5) } else { (25, 6) };
        let lit = if v.m.tx { t.alert } else if v.m.live { t.accent } else { t.dim };
        for k in 0..n {
            fill(lcd, 5 + k * wide, if TALL { 138 } else { 94 }, wide - 2, 3, if k * LEVELS < v.m.level as i32 * n { lit } else { t.card_hi });
        }
    }
    other(lcd, app, v, 5, H - if TALL { 17 } else { 15 }, W - 10, t.bg);
}

pub(super) const MENU: Menu = Menu { title: (0, 13), top: 17, row: 14, gap: 0, left: 12, right: 12, foot: 0, big: false, wheel: false, round: true, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    for k in 0..W / 6 {
        fill(lcd, 2 + k * 6, 13, 4, 2, t.line);
    }
    (t.accent, t.dim, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    if away == Some(0) {
        // One of its tubes, on its side.
        round(lcd, 4, y, W - 8, 14, t.accent);
        round(lcd, 5, y + 1, W - 10, 12, t.card);
        fill(lcd, 4, y + 4, 4, 6, t.accent);
        (t.text, t.accent, t.card)
    } else {
        (t.dim, t.dim, t.bg)
    }
}
