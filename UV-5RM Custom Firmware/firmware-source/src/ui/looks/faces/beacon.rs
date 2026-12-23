// Beacon: for poor eyesight. The name as large as the screen, which turns green
// when you hear somebody and red while you talk, and one word that says so.
// Whoever is heard is shown, whichever side they are on.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = false;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = if v.m.live { v.m.side as usize } else { v.main() };
    let (back, front, word) = if v.m.tx {
        (t.alert, t.bg, "TALKING")
    } else if v.m.live {
        (t.ok, t.bg, "HEARING")
    } else {
        let word = if app.battery_bars() < 2 { "LOW BATT" } else if v.snap.key_locked { "LOCKED" } else { "READY" };
        (t.bg, ink(&v.snap), word)
    };
    let h = if TALL { 126 } else { 100 };
    if v.has(TITLE | LIVE) {
        for (x, y, w, h) in [(0, 0, W, 4), (0, 4, 4, h - 8), (W - 4, 4, 4, h - 8), (0, h - 4, W, 4)] {
            fill(lcd, x, y, w, h, back);
        }
        let s = title(app, &v.snap, i);
        let s = s.as_str();
        // A frequency goes on two lines, at its point.
        let two = if s.len() == 7 && s.as_bytes()[3] == b'.' { [&s[..4], &s[4..]] } else { lines(s, 3, W * 3 / 8) };
        name(lcd, two, (4, 4, W - 8, h - 8), 50, 9, Mid, (front, back));
    }
    // Not every second while you talk.
    if v.has(TITLE | LIVE) || !v.m.tx {
        fill(lcd, 0, h, W, 5, front);
        fill(lcd, 0, h + 5, 6, H - h - 10, front);
        fill(lcd, W - 6, h + 5, 6, H - h - 10, front);
        big(lcd, word, 6, h + 5, W - 12, 17, H - h - 10, 4, Mid, (back, front));
        fill(lcd, 0, H - 5, W, 5, front);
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
