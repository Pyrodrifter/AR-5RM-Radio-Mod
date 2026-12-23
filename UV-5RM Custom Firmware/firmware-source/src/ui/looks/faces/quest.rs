// Quest: a pocket role-playing game. The battery is your health, a caller has something to say.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

// Two bits a pixel, the leftmost in the lowest: ground, ink, light, shade.
const HERO: [u32; 16] = [0x4, 0x4, 0x4, 0x15554, 0x1aaa4, 0x19a64, 0x1aaa4, 0x19564, 0x15554, 0x5df75, 0x475d1, 0x75d0, 0x75d0, 0x5550, 0x5050, 0x15054];
/// Its second and third rows are the waves.
const TOWER: [u32; 13] = [0x100, 0x10441, 0x4104, 0x100, 0x540, 0x440, 0x1450, 0x1110, 0x1450, 0x5014, 0x4544, 0x14005, 0x15555];

#[inline(never)]
fn sprite(lcd: &mut impl Lcd, x: i32, y: i32, w: i32, k: i32, rows: &[u32]) {
    let t = theme::t();
    for (r, row) in rows.iter().enumerate() {
        for q in 0..w {
            let c = [t.bg, t.text, t.card, t.line][(row >> (2 * q) & 3) as usize];
            fill(lcd, x + q * k, y + r as i32 * k, k, k, c);
        }
    }
}

/// A box with a double edge.
fn panel_at(lcd: &mut impl Lcd, y: i32, h: i32) {
    let t = theme::t();
    fill(lcd, 2, y, W - 4, h, t.card);
    icons::draw_outline(lcd, Point::new(2, y), Size::new(W as u32 - 4, h as u32), t.text);
    icons::draw_outline(lcd, Point::new(4, y + 2), Size::new(W as u32 - 8, h as u32 - 4), t.line);
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    // The ground, the size of the hero's pixels, where the tower is, and the rows of what is said.
    let (land, k, tower, [says, freq, more]) = if TALL { (85, 3, 84, [111, 121, 131]) } else { (68, 2, 112, [90, 100, 100]) };
    let bar = if TALL { 18 } else { 48 };
    if v.has(BASE) {
        panel_at(lcd, 2, 27);
        fill(lcd, 0, land, W, 4, t.line);
        for x in 0..W / 13 {
            fill(lcd, 3 + x * 13, land - 3, 2, 3, t.line);
        }
        panel_at(lcd, land + 4, H - land - 5);
        text(lcd, "HP", 54, 5, t.text);
        text(lcd, "S", 60, 15, t.text);
    }
    let gauge = |lcd: &mut _, y: i32, part: i32, of: i32, c: Rgb565| {
        fill(lcd, 68, y, bar + 2, 7, t.text);
        fill(lcd, 69, y + 1, bar, 5, t.card);
        fill(lcd, 70, y + 2, (bar - 2) * part.min(of) / of, 3, c);
    };
    if v.has(TITLE) {
        let s = number(side);
        let mut row = Str::new();
        row.write_str(SIDES[i]).ok();
        row.write_str(if side.channel.is_some() { " LV" } else { " " }).ok();
        row.write_str(s.as_str()).ok();
        cell(lcd, row.as_str(), 8, 5, 42, Left, (t.text, t.card));
        let s = title(app, &v.snap, i);
        big(lcd, s.as_str(), 8, land + 9, W - 16, 11, if TALL { 14 } else { 13 }, 3, Left, (ink(&v.snap), t.card));
        cell(lcd, mhz(side.hz, 5).as_str(), 8, freq, 54, Left, (t.text, t.card));
        cell(lcd, details(side).as_str(), if TALL { 8 } else { 70 }, more, 80, Left, (t.dim, t.card));
    }
    if v.has(STATUS) {
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), 8, 15, 42, Left, (c, t.card));
        let (volt, c) = volts(app, t.text);
        gauge(lcd, 6, app.battery_bars() as i32, 4, c);
        cell(lcd, volt.as_str(), W - 38, 5, 30, Right, (c, t.card));
    }
    if v.has(METER) {
        let c = if v.m.tx { t.alert } else if v.m.live { t.ok } else { t.dim };
        gauge(lcd, 16, v.m.level as i32, LEVELS, c);
        cell(lcd, reading(&v.m).as_str(), W - 38, 15, 30, Right, (t.text, t.card));
    }
    if v.has(LIVE) {
        let hero = if TALL { 14 } else { 30 };
        let (top, tall) = (land - 16 * k, 13 * 3);
        sprite(lcd, hero, top, 10, k, &HERO);
        sprite(lcd, tower, land - tall, 9, 3, &TOWER);
        // Waves from whoever is talking.
        let blank = [0; 2];
        sprite(lcd, hero - 3 * k, top - 2 * k, 9, k, if v.m.tx { &TOWER[1..3] } else { &blank });
        if v.m.tx || !v.m.live {
            sprite(lcd, tower, land - tall + 3, 9, 3, &[0, 0x100]);
        }
        let mut s = Str::new();
        if v.m.tx {
            s.write_str("You are talking!").ok();
        } else if v.m.live {
            if v.m.side as usize != i {
                s.write_str(SIDES[1 - i]).ok();
                s.write_str(" ").ok();
            }
            s.write_str("is calling you!").ok();
        } else {
            s.write_str("All is quiet...").ok();
        }
        cell(lcd, s.as_str(), 8, says, W - 16, Left, (if v.m.tx { t.alert } else if v.m.live { t.ok } else { t.dim }, t.card));
    }
    other(lcd, app, v, 8, H - if TALL { 19 } else { 18 }, W - 16, t.card);
}

pub(super) const MENU: Menu = Menu { title: (0, 18), top: 24, row: 13, gap: 0, left: 19, right: 10, foot: 7, big: false, wheel: false, round: false, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(lcd: &mut impl Lcd) {
    panel_at(lcd, 19, H - 20);
}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    panel_at(lcd, 0, 18);
    (t.text, t.dim, t.card)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 6, y, W - 12, MENU.row, t.card);
    if away == Some(0) {
        // The hand of a game's menu.
        for k in 0..7 {
            fill(lcd, 9, y + 3 + k, 1 + 2 * k.min(6 - k), 1, t.text);
        }
    }
    (t.text, if away == Some(0) { t.text } else { t.dim }, t.card)
}
