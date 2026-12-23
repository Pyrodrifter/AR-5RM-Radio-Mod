// Whisper: the name, thin letters, one line for the signal, and little else.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, w) = (v.main(), W - 20);
    let (name_y, name_h, line) = if TALL { (30, 72, 126) } else { (26, 46, 96) };
    let lit = if v.m.tx { t.alert } else if v.m.live { t.ok } else { t.dim };
    if v.has(STATUS) {
        let (s, c) = state(app, &v.snap);
        cell(lcd, SIDES[i], 10, 9, 8, Left, (t.dim, t.bg));
        fill(lcd, 20, 12, 5, 5, if v.m.live { lit } else { t.bg });
        cell(lcd, s.as_str(), 30, 9, 48, Left, (c, t.bg));
        let (s, c) = volts(app, t.dim);
        cell(lcd, s.as_str(), W - 40, 9, 30, Right, (c, t.bg));
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        name(lcd, lines(s.as_str(), if TALL { 6 } else { 9 }, w), (10, name_y, w, name_h), 18, 2, Left, (ink(&v.snap), t.bg));
        cell(lcd, mhz(v.snap.sides[i].hz, 5).as_str(), 10, line - 16, 60, Left, (t.dim, t.bg));
        cell(lcd, shift(&v.snap.sides[i]), W - 30, line - 16, 20, Right, (t.dim, t.bg));
    }
    if v.has(METER) {
        let on = w * v.m.level as i32 / LEVELS;
        fill(lcd, 10, line, on, 2, lit);
        fill(lcd, 10 + on, line, w - on, 2, t.card_hi);
    }
    other(lcd, app, v, 10, H - if TALL { 24 } else { 21 }, w, t.bg);
}

pub(super) const MENU: Menu = Menu { title: (0, 20), top: 22, row: 14, gap: 1, left: 19, right: 9, foot: 0, big: false, wheel: false, round: false, edge: (0, 0, 0, 1) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    (t.dim, t.dim, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    if away == Some(0) {
        fill(lcd, 10, y + 4, 5, 5, t.accent);
        (t.text, t.accent, t.bg)
    } else {
        (t.dim, t.dim, t.bg)
    }
}
