// Whisper: next to nothing. The name low on the screen, the other side high above it, the
// signal a line up the right edge and the battery one along the top. No bar, no labels.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o, w) = (v.main(), 1 - v.main(), W - 28);
    let (name_y, name_h, line) = if TALL { (74, 60, 142) } else { (56, 44, 110) };
    if v.has(STATUS) {
        let bars = app.battery_bars() as i32;
        let on = (W - 20) * bars.min(4) / 4;
        fill(lcd, 10, 5, on, 1, if bars < 2 { t.alert } else { t.dim });
        fill(lcd, 10 + on, 5, W - 20 - on, 1, t.bg);
        // Only what you would want to know.
        let (s, c) = state(app, &v.snap);
        cell(lcd, if urgent(&v.snap) { s.as_str() } else { "" }, W - 60, line, 42, Right, (c, t.bg));
    }
    if v.has(TITLE | LIVE) {
        let s = title(app, &v.snap, o);
        let c = v.glow(o, if v.dual() { t.text } else { t.dim });
        if v.dual() {
            big(lcd, s.as_str(), 10, 16, w, 13, if TALL { 24 } else { 20 }, 2, Left, (c, t.bg));
        } else {
            cell(lcd, s.as_str(), 10, 16, w, Left, (c, t.bg));
        }
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        name(lcd, lines(s.as_str(), if TALL { 6 } else { 9 }, w), (10, name_y, w, name_h), 18, 2, Left, (ink(&v.snap), t.bg));
        let mut s = Str::new();
        s.write_str(SIDES[i]).ok();
        s.write_str(" ").ok();
        s.write_str(mhz(v.snap.sides[i].hz, 3).as_str()).ok();
        cell(lcd, s.as_str(), 10, line, 54, Left, (t.dim, t.bg));
    }
    if v.has(METER | LIVE) {
        let h = H - 24;
        let on = h * v.m.level as i32 / LEVELS;
        fill(lcd, W - 11, 14, 2, h - on, t.card);
        fill(lcd, W - 11, 14 + h - on, 2, on, v.glow(v.m.side as usize & 1, t.dim));
    }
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
