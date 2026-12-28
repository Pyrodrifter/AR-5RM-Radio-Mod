// Duplex: two radios in one, always the same size, whether dual watch is on or not. Each card
// has its own meter on the outside; the one in use is filled. Side by side on a wide screen,
// one above the other and mirrored on a tall one.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    for i in 0..2 {
        let side = &v.snap.sides[i];
        let main = v.main() == i;
        let c = v.glow(i, if main { t.accent } else { t.card });
        let lit = main || v.heard_on(i);
        let (ink, sub) = if lit { (t.bg, t.bg) } else { (t.text, if v.dual() { t.text } else { t.dim }) };
        let (x, y, w, h) = if TALL { (0, i as i32 * 87, W, 73) } else { (i as i32 * 81, 0, 79, 111) };
        if v.has(TITLE | LIVE) {
            round(lcd, x, y, w, h, c);
            let s = title(app, &v.snap, i);
            let plate = if lit { t.bg } else { t.accent };
            let letter = (if lit { c } else { t.bg }, plate);
            if TALL {
                // The letter and the meter are on the outer edge, so B is upside down to A.
                let (top, mid, low) = if i == 0 { (y + 16, y + 40, y + 59) } else { (y + 35, y + 16, y + 4) };
                round(lcd, 5, top, 21, 21, plate);
                big(lcd, SIDES[i], 9, top + 3, 13, 13, 15, 3, Left, letter);
                cell(lcd, number(side).as_str(), 31, top + 1, 24, Left, (sub, c));
                cell(lcd, power(side), 31, top + 11, 24, Left, (sub, c));
                cell(lcd, mhz(side.hz, 5).as_str(), W - 60, top + 1, 54, Right, (sub, c));
                cell(lcd, tone_text(side).as_str(), W - 60, top + 11, 36, Right, (sub, c));
                cell(lcd, shift(side), W - 24, top + 11, 18, Right, (sub, c));
                let (y, h) = if i == 0 { (mid, 26) } else { (low + 1, 28) };
                big(lcd, s.as_str(), 6, y, W - 12, 17, h.min(24), 3, Left, (ink, c));
            } else {
                round(lcd, x + 5, 5, 26, 26, plate);
                big(lcd, SIDES[i], x + 10, 9, 16, 16, 18, 4, Left, letter);
                cell(lcd, number(side).as_str(), x + w - 24, 7, 18, Right, (sub, c));
                cell(lcd, power(side), x + w - 30, 18, 24, Right, (sub, c));
                // A frequency goes on two lines, at its point.
                let s = s.as_str();
                let two = if s.len() == 7 && s.as_bytes()[3] == b'.' { [&s[..4], &s[4..]] } else { lines(s, 5, w - 12) };
                name(lcd, two, (x + 6, 37, w - 12, 42), 15, 3, Left, (ink, c));
                cell(lcd, mhz(side.hz, 5).as_str(), x + 6, 82, 54, Left, (sub, c));
                cell(lcd, tone_text(side).as_str(), x + 6, 92, 36, Left, (sub, c));
                cell(lcd, shift(side), x + 48, 92, 18, Left, (sub, c));
            }
        }
        if v.has(TITLE | LIVE | METER) {
            let on = if lit { t.bg } else if v.m.live { t.accent } else { t.dim };
            let off = if lit { blend(c, t.bg, 4) } else { t.card_hi };
            for k in 0..LEVELS {
                let color = if k < v.level(i) { on } else { off };
                if TALL {
                    fill(lcd, 6 + k * 9, if i == 0 { y + 5 } else { y + h - 11 }, 8, 6, color);
                } else {
                    // Up the outer edge? The cards are narrow: along the bottom, growing outwards.
                    let x = if i == 0 { x + w - 11 - k * 5 } else { x + 7 + k * 5 };
                    fill(lcd, x, 108 - k / 2, 4, 1 + k / 2, color);
                }
            }
        }
    }
    // Between them, or below: what counts for both.
    let y = if TALL { 75 } else { 115 };
    if v.has(STATUS) {
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), 6, y, 42, Left, (c, t.bg));
        let (s, c) = volts(app, t.dim);
        cell(lcd, s.as_str(), W - 30, y, 24, Right, (c, t.bg));
    }
    if v.has(METER) {
        cell(lcd, reading(&v.m).as_str(), W / 2 - 15, y, 36, Mid, (t.text, t.bg));
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 14), top: 15, row: 16, gap: 2, left: 9, right: 9, foot: 0, big: false, wheel: false, round: true, edge: (2, 2, 2, 2) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    (t.text, t.dim, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    let c = match away {
        Some(0) => (t.bg, t.bg, t.accent),
        Some(_) => (t.text, t.dim, t.card),
        None => return (t.text, t.text, t.bg),
    };
    round(lcd, 0, y, W, 14, c.2);
    c
}
