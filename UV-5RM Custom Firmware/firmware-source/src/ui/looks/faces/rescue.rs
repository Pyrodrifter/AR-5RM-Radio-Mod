// Rescue: for search and rescue. A board with a row for each side: how long ago it was heard,
// how well, and who it is, all to be read at arm's length. The timers keep counting in menus.
// With dual watch on both rows are the same size.

const HIST: usize = 1;
const TICKS: bool = true;
const CLEARS: bool = true;

/// The hazard tape down the left edge.
const TAPE: i32 = 9;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    if v.has(BASE) {
        for y in 0..H {
            let k = (y + 6) % 14;
            // Slanted black bars on yellow.
            let pixels = (0..TAPE).map(|x| if (k + x) % 14 < 7 { t.accent } else { t.bg });
            lcd.fill_contiguous(&Rectangle::new(Point::new(0, y), Size::new(TAPE as u32, 1)), pixels).ok();
        }
    }
    let foot = 13;
    let room = H - foot;
    // The rows' heights: the same, or most of it for the side in use.
    let first = if v.dual() { room / 2 } else if i == 0 { room * 7 / 10 } else { room - room * 7 / 10 };
    for k in 0..2 {
        let (y, h) = if k == 0 { (0, first) } else { (first, room - first) };
        row(lcd, app, v, k, y, h - 2);
    }
    let side = &v.snap.sides[i];
    let y = H - foot + 2;
    if v.has(TITLE) {
        cell(lcd, power(side), TAPE + 4, y, 24, Left, (t.accent, t.bg));
        cell(lcd, tone_text(side).as_str(), TAPE + 34, y, 36, Left, (t.dim, t.bg));
        if !TALL {
            cell(lcd, shift(side), TAPE + 70, y, 18, Left, (t.dim, t.bg));
        }
    }
    if v.has(STATUS) {
        // Battery blocks, or the keylock or VOX.
        let bars = app.battery_bars() as i32;
        let (s, c) = volts(app, t.ok);
        let (note, nc) = state(app, &v.snap);
        let x = W - 26;
        cell(lcd, s.as_str(), x, y, 24, Right, (c, t.bg));
        let on = urgent(&v.snap) && !v.snap.is_transmitting;
        fill(lcd, x - 28, y, 26, 10, t.bg);
        if on {
            text(lcd, note.as_str(), x - 28, y, nc);
        } else {
            for k in 0..4 {
                fill(lcd, x - 26 + k * 6, y + 1, 5, 8, if k < bars { c } else { t.card_hi });
            }
        }
    }
}

/// One side's row: its letter on a tile, its name, the timer, and how well it was heard.
fn row(lcd: &mut impl Lcd, app: &app::App, v: &View, k: usize, y: i32, h: i32) {
    let t = theme::t();
    let main = v.main() == k;
    let (x, tile) = (TAPE + 2, if h < 50 { 24 } else { 28 });
    let (x1, w) = (x + tile + 3, W - x - tile - 3);
    let on = v.glow(k, if main { t.accent } else if v.dual() { t.text } else { t.dim });
    // Small rows have the name and the timer on one line each, large ones a line more.
    let tall = h > 70;
    let name_h = if tall { h - 48 } else { (h - 18).min(24) };
    if v.has(TITLE | LIVE) {
        fill(lcd, x, y, tile, h, on);
        big(lcd, SIDES[k], x + 3, y + 4, tile - 6, 18, 22.min(h - 8), 4, Mid, (t.bg, on));
        if h > 50 {
            cell(lcd, number(&v.snap.sides[k]).as_str(), x + 3, y + h - 13, tile - 6, Mid, (t.bg, on));
        }
        fill(lcd, x1 - 1, y, w + 1, name_h + 5, t.card);
        let s = title(app, &v.snap, k);
        let c = (if main { ink(&v.snap) } else if v.dual() { t.text } else { t.dim }, t.card);
        let two = if tall && TALL && !v.dual() { lines(s.as_str(), 6, w - 6) } else { [s.as_str(), ""] };
        name(lcd, two, (x1 + 2, y + 3, w - 5, name_h), 16, 3, Left, c);
        // Where it is, under the name if there is room.
        if tall {
            fill(lcd, x1 - 1, y + name_h + 5, w + 1, 12, t.card);
            cell(lcd, mhz(v.snap.sides[k].hz, 5).as_str(), x1 + 2, y + name_h + 5, 54, Left, (t.dim, t.card));
        }
    }
    let y1 = y + name_h + 5 + if tall { 12 } else { 0 };
    let h1 = y + h - y1;
    let mut s = Str::new();
    let c = if v.m.tx && main {
        clock(&mut s, app.tx_elapsed_seconds());
        t.alert
    } else if v.heard_on(k) {
        s.write_str("NOW").ok();
        t.ok
    } else {
        s = ago(v, k);
        if v.heard[k].is_some() { t.accent } else { t.dim }
    };
    let sig = if h1 < 16 || w < 80 { 26 } else { 46 };
    if v.has(TICK | TITLE | LIVE | STATUS) {
        big(lcd, s.as_str(), x1 + 2, y1, w - sig - 2, if tall { 17 } else { 12 }, h1 - 3, if tall { 4 } else { 3 }, Left, (c, t.card));
        fill(lcd, x1 - 1, y1, 3, h1, t.card);
        fill(lcd, x1 - 1, y1 + h1 - 3, w + 1 - sig, 3, t.card);
    }
    if v.has(METER | LIVE | TITLE) {
        let (word, c) = match v.level(k) {
            _ if v.m.tx && main => ("TX", t.alert),
            0 => ("NONE", t.dim),
            1..=4 => ("WEAK", t.alert),
            5..=8 => ("FAIR", t.warn),
            _ => ("GOOD", t.ok),
        };
        // Filled while it is there, only the word afterwards.
        let live = v.heard_on(k) || v.m.tx && main;
        let (front, back) = if live { (t.bg, c) } else { (c, t.card) };
        fill(lcd, W - sig, y1, sig, h1, back);
        if sig > 30 {
            big(lcd, word, W - sig + 3, y1 + (h1 - 14) / 2, sig - 6, 9, 14, 3, Mid, (front, back));
        } else {
            text(lcd, word, W - sig + (sig - word.len() as i32 * 6) / 2, y1 + (h1 - 10) / 2, front);
        }
    }
}

pub(super) const MENU: Menu = Menu { title: (5, 15), top: 20, row: 20, gap: 2, left: 10, right: 4, foot: 0, big: true, wheel: false, round: false, edge: (0, 3, 0, 3) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    fill(lcd, 0, 0, W, 19, t.accent);
    for k in 0..W / 12 + 1 {
        fill(lcd, k * 12, 0, 6, 4, t.bg);
    }
    (t.bg, t.bg, t.accent)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    let c = match away {
        Some(0) => (t.bg, t.bg, t.accent),
        Some(_) => (t.text, t.accent, t.card),
        None => return (t.text, t.text, t.bg),
    };
    fill(lcd, 0, y, W, 18, c.2);
    if away == Some(0) {
        for k in 0..3 {
            fill(lcd, 0, y + 3 + k * 6, 6, 3, t.bg);
        }
    }
    c
}
