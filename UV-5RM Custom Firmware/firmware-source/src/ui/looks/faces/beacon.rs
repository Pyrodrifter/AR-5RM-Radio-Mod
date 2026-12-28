// Beacon: for poor eyesight. The name as large as fits, a word that says what goes on, and
// two tiles, A and B, for which side it is on. Whoever is heard is shown, whichever side.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = if v.m.live { v.m.side as usize & 1 } else { v.main() };
    let (back, front, word) = if v.m.tx {
        (t.alert, t.bg, "TALKING")
    } else if v.m.live {
        (t.ok, t.bg, "HEARING")
    } else {
        let word = if app.battery_bars() < 2 { "LOW BATT" } else if v.snap.key_locked { "LOCKED" } else { "READY" };
        (t.bg, ink(&v.snap), word)
    };
    // The name, the word, and the two tiles: beside them, or on top.
    let ((x, y, w, h), (wy, wh), tiles) = if TALL {
        ((0, 40, W, 86), (128, 32), [(0, 0), (66, 0)])
    } else {
        ((0, 0, 120, 92), (94, 34), [(124, 0), (124, 65)])
    };
    let (tw, th) = if TALL { (62, 37) } else { (36, 63) };
    if v.has(TITLE | LIVE) {
        for (x, y, w, h) in [(x, y, w, 3), (x, y + 3, 3, h - 6), (x + w - 3, y + 3, 3, h - 6), (x, y + h - 3, w, 3)] {
            fill(lcd, x, y, w, h, back);
        }
        let s = title(app, &v.snap, i);
        let s = s.as_str();
        // A frequency goes on two lines, at its point.
        let two = if s.len() == 7 && s.as_bytes()[3] == b'.' { [&s[..4], &s[4..]] } else { lines(s, 3, w * 3 / 8) };
        name(lcd, two, (x + 3, y + 3, w - 6, h - 6), 40, 8, Mid, (front, back));
        for (k, (x, y)) in tiles.into_iter().enumerate() {
            let lit = k == i;
            let c = if !lit { t.card } else if v.m.live { back } else { t.accent };
            fill(lcd, x, y, tw, th, c);
            let ink = if lit { t.bg } else if v.dual() { t.text } else { t.dim };
            let (lw, lh) = if TALL { (28, 27) } else { (26, 40) };
            big(lcd, SIDES[k], x + 5, y + (th - lh) / 2, tw - 10, lw, lh, 6, Mid, (ink, c));
        }
    }
    // Not every second while you talk.
    if v.has(TITLE | LIVE) || v.has(STATUS) && !v.m.tx {
        fill(lcd, x, wy, w, 5, front);
        fill(lcd, x, wy + 5, 4, wh - 10, front);
        fill(lcd, x + w - 4, wy + 5, 4, wh - 10, front);
        big(lcd, word, x + 4, wy + 5, w - 8, 17, wh - 10, 4, Mid, (back, front));
        fill(lcd, x, wy + wh - 5, w, 5, front);
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 20), top: 20, row: 20, gap: 0, left: 4, right: 4, foot: 0, big: true, wheel: false, round: false, edge: (0, 3, 0, 3) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.text);
    (t.bg, t.bg, t.text)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    let c = if away == Some(0) { (t.bg, t.bg, t.accent) } else { (t.text, t.text, t.bg) };
    fill(lcd, 0, y, W, MENU.row, c.2);
    c
}
