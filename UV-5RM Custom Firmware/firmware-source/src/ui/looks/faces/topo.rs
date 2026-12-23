// Topo: a hiking map. The trail to the flag fills up with the signal.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = false;

const TRAIL: [(i32, i32); 7] = if TALL {
    [(8, 105), (28, 93), (46, 98), (62, 80), (82, 82), (98, 94), (117, 86)]
} else {
    [(6, 88), (24, 76), (46, 82), (64, 68), (84, 84), (118, 86), (146, 66)]
};
const LAND: i32 = if TALL { 112 } else { 94 };

/// The ground's height in contour lines.
fn height(x: i32, y: i32) -> i32 {
    let v = 6 * wave(x * 21 + 384) + 5 * wave(y * 28 + x * 9) + 4 * wave((x + y) * 16 + 1304);
    (v + 4350) / 435
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    let (box_w, box_h) = if TALL { (78, 44) } else { (122, 26) };
    if v.has(BASE) {
        fill(lcd, 0, 0, W, 14, t.text);
        let land = Rectangle::new(Point::new(0, 14), Size::new(W as u32, LAND as u32 - 14));
        let pixels = land.points().map(|p| {
            let h = height(p.x, p.y);
            if h < 5 {
                t.card
            } else if h != height(p.x + 1, p.y) || h != height(p.x, p.y + 1) {
                if h % 4 == 2 { t.line } else { t.card_hi }
            } else {
                t.bg
            }
        });
        lcd.fill_contiguous(&land, pixels).ok();
        fill(lcd, 0, LAND, W, 1, t.text);
        fill(lcd, 0, LAND + 1, W, H - LAND - 1, t.bg);
        icons::draw_outline(lcd, Point::new(4, 17), Size::new(box_w as u32, box_h as u32), t.text);
        // The pole of the flag at the end.
        let (x, y) = TRAIL[6];
        fill(lcd, x, y - 16, 1, 17, t.text);
    }
    if v.has(STATUS) {
        cell(lcd, tag(&v.snap, i).as_str(), 4, 2, 36, Left, (t.bg, t.text));
        // A colour behind what needs your attention.
        let (s, c) = state(app, &v.snap);
        let on = v.snap.is_transmitting || v.snap.key_locked || v.snap.vox;
        let len = if on { s.as_str().len() as i32 * 6 } else { 0 };
        cell(lcd, s.as_str(), 44, 2, len, Left, (t.bg, c));
        cell(lcd, if on { "" } else { s.as_str() }, 44 + len, 2, 42 - len, Left, (t.bg, t.text));
        let (s, c) = volts(app, t.text);
        cell(lcd, s.as_str(), W - 34, 2, 30, Right, (t.bg, c));
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        fill(lcd, 5, 18, box_w - 2, box_h - 2, t.bg);
        name(lcd, lines(s.as_str(), if TALL { 5 } else { 12 }, box_w - 10), (9, 21, box_w - 10, box_h - 8), 14, 3, Left, (ink(&v.snap), t.bg));
        let y = LAND + 4;
        cell(lcd, mhz(side.hz, 5).as_str(), 4, y, 54, Left, (t.text, t.bg));
        let more = details(side);
        if TALL {
            cell(lcd, more.as_str(), 4, y + 10, W - 8, Left, (t.dim, t.bg));
        } else {
            cell(lcd, more.as_str(), 64, y, 92, Left, (t.dim, t.bg));
        }
    }
    let color = if v.m.tx { t.alert } else if v.m.live { t.ok } else { t.accent };
    if v.has(LIVE) {
        let (x, y) = TRAIL[6];
        for k in 0..5 {
            fill(lcd, x + 1, y - 16 + k, 2 * k + 2, 1, color);
            fill(lcd, x + 1, y - 7 - k, 2 * k + 2, 1, color);
        }
    }
    if v.has(METER) {
        for k in 0..36 {
            let ((ax, ay), (bx, by), d) = (TRAIL[k / 6], TRAIL[k / 6 + 1], k as i32 % 6);
            let on = k as i32 * LEVELS < v.m.level as i32 * 36;
            fill(lcd, ax + (bx - ax) * d / 6 - 1, ay + (by - ay) * d / 6 - 1, 3, 2, if on { color } else { t.dim });
        }
        if TALL {
            cell(lcd, reading(&v.m).as_str(), W - 40, LAND + 4, 36, Right, (t.text, t.bg));
        } else {
            cell(lcd, reading(&v.m).as_str(), 88, 2, 36, Mid, (t.bg, t.text));
        }
    }
    other(lcd, app, v, 4, H - if TALL { 19 } else { 17 }, W - 8, t.bg);
}

pub(super) const MENU: Menu = Menu { title: (0, 14), top: 16, row: 14, gap: 1, left: 18, right: 9, foot: 0, big: false, wheel: false, round: false, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.text);
    (t.bg, t.bg, t.text)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    if away.is_some() {
        // The trail, with the flag where you are.
        for k in 0..2 {
            fill(lcd, 6, y + 2 + k * 7, 2, 4, t.dim);
        }
    }
    if away == Some(0) {
        icons::draw_outline(lcd, Point::new(14, y), Size::new(W as u32 - 18, 13), t.text);
        fill(lcd, 4, y, 1, 14, t.text);
        for k in 0..7 {
            fill(lcd, 5, y + k, 2 + 2 * k.min(6 - k), 1, t.accent);
        }
        (t.text, t.accent, t.bg)
    } else {
        (t.text, t.dim, t.bg)
    }
}
