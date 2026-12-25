// Boarding: a boarding pass, from where you transmit to where you receive.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    let (paper, ink, small) = (t.text, t.bg, blend(t.text, t.bg, 10));
    // The name's height, the rows of the fields, the line to tear along, and the bar code.
    let (high, from, seat, tear, code) = if TALL { (20, 48, 72, 98, 122) } else { (17, 41, 62, 84, 104) };
    let to = if TALL { 76 } else { 104 };
    if v.has(BASE) {
        round(lcd, 4, 4, W - 8, H - 8, paper);
        for (x, y, s) in [(10, from, "FROM TX"), (to, from, "TO RX"), (10, seat, "SEAT"), (42, seat, "CLASS  GATE")] {
            text(lcd, s, x, y, small);
        }
        // The aeroplane.
        let (x, y) = ((52 + to) / 2 - 7, from + 14);
        fill(lcd, x, y, 14, 2, small);
        for k in 0..5 {
            fill(lcd, x + 4 + k, y - 4 + k, 2, 1, small);
            fill(lcd, x + 4 + k, y + 5 - k, 2, 1, small);
        }
        fill(lcd, x, y - 2, 2, 6, small);
        for x in 3..W / 5 - 2 {
            fill(lcd, x * 5, tear, 3, 1, small);
        }
        for (k, w) in [2, 4, 5, 5, 5, 4, 2].into_iter().enumerate() {
            fill(lcd, 4, tear - 3 + k as i32, w, 1, t.bg);
            fill(lcd, W - 4 - w, tear - 3 + k as i32, w, 1, t.bg);
        }
    }
    if v.has(STATUS | LIVE) {
        let c = if v.m.tx { t.alert } else if v.m.live { t.ok } else { t.accent };
        round(lcd, 4, 4, W - 8, 16, c);
        fill(lcd, 4, 12, W - 8, 8, c);
        let (s, sc) = state(app, &v.snap);
        let on = v.snap.key_locked && !v.m.tx;
        if v.m.live && !v.m.tx {
            text(lcd, "RX NOW", 10, 7, t.bg);
        } else {
            cell(lcd, s.as_str(), 10, 7, 42, Left, (t.bg, if on { sc } else { c }));
        }
        let (s, sc) = volts(app, c);
        cell(lcd, s.as_str(), W - 34, 7, 24, Right, (t.bg, sc));
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        // On a coloured strip while something is being typed.
        let c = if typing(&v.snap) { t.warn } else { paper };
        big(lcd, s.as_str(), 10, 22, W - 20, 15, high, 3, Left, (ink, c));
        cell(lcd, mhz(side.tx_hz, 3).as_str(), 10, from + 10, 42, Left, (ink, paper));
        cell(lcd, mhz(app.side_freq_hz(i), 3).as_str(), to, from + 10, 42, Left, (ink, paper));
        cell(lcd, number(side).as_str(), 10, seat + 10, 18, Left, (ink, paper));
        cell(lcd, details(side).as_str(), 42, seat + 10, 78, Left, (ink, paper));
    }
    if v.has(METER) {
        // The bar code, which gets printed as far as the signal goes.
        let lit = (W - 20) * v.m.level as i32 / LEVELS;
        let high = if TALL { 20 } else { 17 };
        let (mut x, mut k) = (0, 0);
        while x < W - 24 {
            let w = 1 + k * 7 % 5 % 3;
            fill(lcd, 10 + x, code, w, high, if x < lit { ink } else { blend(t.text, t.bg, 4) });
            x += w + 1 + k * 3 % 7 % 2;
            k += 1;
        }
        let x = if TALL { 10 } else { W - 40 };
        cell(lcd, reading(&v.m).as_str(), x, if TALL { 144 } else { from + 21 }, 30, if TALL { Left } else { Right }, (ink, paper));
    }
    stub(lcd, app, v, 10, tear + if TALL { 6 } else { 4 }, W - 20);
}

/// The other side, as on the other screens but in ink on paper.
fn stub(lcd: &mut impl Lcd, app: &app::App, v: &View, x: i32, y: i32, w: i32) {
    if v.has(TITLE | LIVE) {
        let t = theme::t();
        let i = 1 - v.main();
        let bg = if v.heard_on(i) { t.ok } else { t.text };
        let s = title(app, &v.snap, i);
        cell(lcd, SIDES[i], x, y + 2, 11, Left, (t.bg, t.text));
        if v.snap.dual_standby {
            big(lcd, s.as_str(), x + 11, y, w - 11, 11, 14, 2, Left, (t.bg, bg));
        } else {
            // The large letters it had with dual watch on are taller.
            fill(lcd, x + 11, y, w - 11, 14, bg);
            text(lcd, &s.as_str()[..s.as_str().len().min((w as usize - 12) / 6)], x + 12, y + 2, blend(t.text, t.bg, 10));
        }
    }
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
