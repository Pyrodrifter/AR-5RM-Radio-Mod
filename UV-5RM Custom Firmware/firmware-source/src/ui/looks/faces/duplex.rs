// Duplex: both sides the same size on a card each. The one in use is filled, green while it
// hears somebody and red while you talk.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (h, mid) = if TALL { (71, 75) } else { (57, 59) };
    for i in 0..2 {
        let side = &v.snap.sides[i];
        let y = if i == 0 { 0 } else { H - h };
        let (heard, main) = (v.heard_on(i), v.main() == i);
        let lit = heard || main;
        let c = if main && v.m.tx { t.alert } else if heard { t.ok } else if main { t.accent } else { t.card };
        let (ink, sub) = if lit { (t.bg, t.bg) } else { (t.text, t.dim) };
        if v.has(TITLE | LIVE) {
            let plate = if lit { t.bg } else { t.accent };
            round(lcd, 0, y, W, h, c);
            round(lcd, 5, y + 5, 20, 20, plate);
            big(lcd, SIDES[i], 9, y + 8, 12, 12, 14, 3, Left, (if lit { c } else { t.bg }, plate));
            let more = details(side);
            let mut s = Str::new();
            if TALL {
                cell(lcd, number(side).as_str(), 30, y + 5, 54, Left, (sub, c));
                cell(lcd, power(side), 30, y + 16, 54, Left, (sub, c));
                s.write_str(mhz(side.hz, 5).as_str()).ok();
                s.write_str(more.as_str().strip_prefix(power(side)).unwrap_or("")).ok();
                cell(lcd, s.as_str(), 6, y + 56, W - 12, Left, (sub, c));
            } else {
                s.write_str(number(side).as_str()).ok();
                s.write_str(" ").ok();
                s.write_str(mhz(side.hz, 5).as_str()).ok();
                cell(lcd, s.as_str(), 30, y + 5, 84, Left, (sub, c));
                cell(lcd, more.as_str(), 30, y + 16, 90, Left, (sub, c));
            }
            big(lcd, title(app, &v.snap, i).as_str(), 6, y + 30, W - 12, 17, if TALL { 22 } else { 21 }, 3, Left, (ink, c));
        }
        if v.has(TITLE | LIVE | METER) {
            let level = if v.m.side as usize == i { v.m.level as i32 } else { 0 };
            for k in 0..6 {
                let on = if lit { t.bg } else if v.m.live { t.accent } else { t.dim };
                let off = if lit { blend(c, t.bg, 4) } else { t.card_hi };
                fill(lcd, W - 36 + k * 5, y + 21 - k * 3, 4, 4 + k * 3, if k * LEVELS < level * 6 { on } else { off });
            }
        }
    }
    if v.has(STATUS) {
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), 6, mid, 42, Left, (c, t.bg));
        let (s, c) = volts(app, t.dim);
        cell(lcd, s.as_str(), W - 36, mid, 30, Right, (c, t.bg));
    }
    if v.has(METER) {
        cell(lcd, reading(&v.m).as_str(), W / 2 - 15, mid, 36, Mid, (t.text, t.bg));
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
