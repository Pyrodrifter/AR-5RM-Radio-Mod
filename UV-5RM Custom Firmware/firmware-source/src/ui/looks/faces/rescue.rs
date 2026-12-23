// Rescue: for search and rescue. How long ago somebody was heard, how well, and
// the battery, all to be read at arm's length. The timer keeps counting in menus.

const HIST: usize = 1;
const TICKS: bool = true;
const CLEARS: bool = true;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    let head = (t.bg, t.accent);
    let (name_h, row) = if TALL { (27, 53) } else { (20, 45) };
    if v.has(BASE) {
        for y in 0..6 {
            fill(lcd, 0, y, W, 1, t.accent);
            for k in 0..W / 12 + 1 {
                let x = 5 - y + k * 12;
                fill(lcd, x, y, 6.min(W - x), 1, t.bg);
            }
        }
        fill(lcd, 0, 6, W, row - 8, t.accent);
        if TALL {
            fill(lcd, 0, row, W, 42, t.card);
            fill(lcd, 65, 97, 63, 38, t.card);
        } else {
            fill(lcd, 0, row, 99, 42, t.card);
            fill(lcd, 0, 89, W, 17, t.card);
        }
    }
    if v.has(STATUS) {
        cell(lcd, tag(&v.snap, i).as_str(), 4, 7, 32, Left, head);
        let (s, _) = state(app, &v.snap);
        // The time you have been talking is below.
        let plain = v.snap.is_transmitting || !(v.snap.key_locked || v.snap.vox);
        cell(lcd, if plain { power(side) } else { s.as_str() }, 42, 7, 24, Left, head);
        cell(lcd, mhz(side.hz, 3).as_str(), W - 46, 7, 42, Right, head);
        if TALL {
            let (s, c) = volts(app, t.text);
            text(lcd, "BATTERY", 71, 100, t.accent);
            big(lcd, s.as_str(), 69, 113, 55, 14, 18, 3, Mid, (c, t.card));
        } else {
            text(lcd, "BATTERY", 4, 92, t.accent);
            let bars = app.battery_bars() as i32;
            let (s, c) = volts(app, t.ok);
            for k in 0..4 {
                fill(lcd, 52 + k * 17, 92, 15, 11, if k < bars { c } else { t.card_hi });
            }
            cell(lcd, s.as_str(), W - 34, 92, 30, Right, (c, t.card));
        }
    }
    if v.has(TITLE) {
        big(lcd, title(app, &v.snap, i).as_str(), 4, 19, W - 8, 18, name_h, 4, Mid, head);
    }
    let ago = v.heard.map(|at| v.now.wrapping_sub(at));
    let mut s: Str = Str::new();
    let (label, c) = if v.m.tx {
        clock(&mut s, app.tx_elapsed_seconds());
        ("TALKING", t.alert)
    } else if v.m.live {
        s.write_str("NOW").ok();
        ("HEARING", t.ok)
    } else {
        match ago {
            // Minutes and seconds, then hours and minutes.
            Some(n) if n < 3600 => clock(&mut s, n),
            Some(n) if n < 360_000 => {
                clock(&mut s, n / 60);
                s.write_str("H").ok();
            }
            _ => { s.write_str("-:--").ok(); }
        }
        ("LAST HEARD", t.accent)
    };
    cell(lcd, label, 4, row + 3, 90, Left, (c, t.card));
    big(lcd, s.as_str(), 4, row + 16, if TALL { W - 8 } else { 92 }, 18, 22, 4, Left, (t.text, t.card));

    if v.has(METER | LIVE) {
        let (word, c) = match v.m.level {
            _ if v.m.tx => ("TX", t.alert),
            0 => ("NONE", t.dim),
            1..=4 => ("WEAK", t.alert),
            5..=8 => ("FAIR", t.warn),
            _ => ("GOOD", t.ok),
        };
        // Filled while it is there, only the word afterwards.
        let (front, back) = if v.m.live { (t.bg, c) } else { (c, t.card) };
        let (x, y, w, h) = if TALL { (0, 97, 63, 38) } else { (101, row, W - 101, 42) };
        fill(lcd, x, y, w, 16, back);
        text(lcd, "SIGNAL", x + (w - 36) / 2, y + 3, if v.m.live { front } else { t.accent });
        fill(lcd, x, y + 16, 4, 18, back);
        big(lcd, word, x + 4, y + 16, w - 8, 11, 18, 3, Mid, (front, back));
        fill(lcd, x + w - 4, y + 16, 4, 18, back);
        fill(lcd, x, y + 34, w, h - 34, back);
    }
    other(lcd, app, v, 4, H - if TALL { 20 } else { 18 }, W - 8, t.bg);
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
