// Terminal: a computer from before windows, which types what the radio does.

const HIST: usize = 1;
const TICKS: bool = true;
const CLEARS: bool = true;

#[inline(never)]
fn line(lcd: &mut impl Lcd, row: i32, s: &str, color: Rgb565) {
    cell(lcd, s, 3, 3 + row * 11, W - 6, Left, (color, theme::t().bg));
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    // The rows of what the command found, and of the signal.
    let (found, signal) = if TALL { (6, 9) } else { (4, 6) };
    if v.has(BASE) {
        text(lcd, "BAOFENG OS", 3, 3, t.dim);
    }
    if v.has(STATUS) {
        let (s, c) = state(app, &v.snap);
        let (x, y) = if TALL { (W - 51, 14) } else { (75, 3) };
        cell(lcd, s.as_str(), x, y, 48, if TALL { Right } else { Left }, (c, t.bg));
        let (s, c) = volts(app, t.dim);
        cell(lcd, s.as_str(), W - 33, 3, 30, Right, (c, t.bg));
    }
    if v.has(TITLE) {
        let mut s = Str::new();
        s.write_str(">TUNE ").ok();
        s.write_str(tag(&v.snap, i).as_str()).ok();
        cell(lcd, s.as_str(), 3, 14, 72, Left, (t.accent, t.bg));
        let s = title(app, &v.snap, i);
        let c = (ink(&v.snap), t.bg);
        if TALL {
            name(lcd, lines(s.as_str(), 7, W - 12), (9, 26, W - 12, 40), 14, 2, Left, c);
        } else {
            big(lcd, s.as_str(), 9, 26, W - 12, 13, 18, 2, Left, c);
        }
        let mut s = Str::new();
        s.write_str(" RX ").ok();
        s.write_str(mhz(app.side_freq_hz(i), 3).as_str()).ok();
        if TALL {
            line(lcd, found, s.as_str(), t.accent);
            s = Str::new();
        } else {
            s.write_str(" ").ok();
        }
        s.write_str(" TX ").ok();
        s.write_str(mhz(side.tx_hz, 3).as_str()).ok();
        line(lcd, if TALL { found + 1 } else { found }, s.as_str(), t.accent);
        let mut s = Str::new();
        s.write_str(" ").ok();
        s.write_str(details(side).as_str()).ok();
        line(lcd, signal - 1, s.as_str(), t.accent);
    }
    if v.has(METER) {
        let mut s = Str::new();
        s.write_str(">SIGNAL ").ok();
        s.write_str(reading(&v.m).as_str()).ok();
        line(lcd, signal, s.as_str(), t.accent);
        let mut s = Str::new();
        s.write_str(" ").ok();
        let long = if TALL { 18 } else { 22 };
        for k in 0..long {
            s.write_str(if k * LEVELS < v.m.level as i32 * long { "#" } else { "-" }).ok();
        }
        line(lcd, signal + 1, s.as_str(), if v.m.tx { t.alert } else if v.m.live { t.text } else { t.dim });
    }
    // What it is doing now, and the cursor.
    let mut s = Str::new();
    s.write_str(">").ok();
    let c = if v.m.tx {
        s.write_str("TALKING ").ok();
        clock(&mut s, app.tx_elapsed_seconds());
        t.alert
    } else if v.m.live {
        s.write_str("HEARING ").ok();
        s.write_str(SIDES[v.m.side as usize & 1]).ok();
        t.text
    } else {
        if let Some(at) = v.heard {
            s.write_str("QUIET FOR ").ok();
            clock(&mut s, v.now.wrapping_sub(at));
        }
        t.accent
    };
    line(lcd, signal + 2, s.as_str(), c);
    if v.now & 1 == 0 {
        fill(lcd, 5 + s.as_str().len() as i32 * 6, 3 + (signal + 2) * 11, 6, 9, t.text);
    }
    other(lcd, app, v, 3, H - 17, W - 6, t.bg);
}

pub(super) const MENU: Menu = Menu { title: (0, 15), top: 17, row: 11, gap: 1, left: 11, right: 4, foot: 0, big: false, wheel: false, round: false, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    text(lcd, ">", 3, 3, t.accent);
    (t.accent, t.dim, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    let c = if away == Some(0) { (t.bg, t.bg, t.text) } else { (t.accent, t.dim, t.bg) };
    fill(lcd, 0, y, W, MENU.row, c.2);
    if away == Some(0) {
        text(lcd, ">", 3, y, t.bg);
    }
    c
}
