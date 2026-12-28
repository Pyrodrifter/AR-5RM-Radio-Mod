// Terminal: a computer without windows. Load bars on top, the channel, a log of who was heard,
// and a status bar that lists the other side as the next window. With dual watch on the
// screen is split into two panes.

const HIST: usize = 1;
const TICKS: bool = true;
const CLEARS: bool = true;

/// The last ones heard (1 and 2: the side) or sent (3), newest first: who, from when, until when.
type Log = [(u8, u32, u32); 4];

fn note(log: &mut Log, who: u8, now: u32) {
    if log[0].0 == who && now.wrapping_sub(log[0].2) < 3 {
        log[0].2 = now;
    } else {
        log.copy_within(0..3, 1);
        log[0] = (who, now, now);
    }
}

/// `SIG[|||||     S9+37]`, in letters.
#[inline(never)]
fn load(lcd: &mut impl Lcd, label: &str, (x, y, w): (i32, i32, i32), (on, of): (i32, i32), value: &str, c: Rgb565) {
    let t = theme::t();
    let at = cell_to(lcd, label, x, y, t.accent);
    let at = cell_to(lcd, "[", at, y, t.text);
    let n = (x + w - at) / 6 - 1;
    let room = n - value.len() as i32;
    let lit = (n * on / of).min(room);
    cell(lcd, &"||||||||||||||||||||||"[..lit.max(0) as usize], at, y, room * 6, Left, (c, t.bg));
    cell(lcd, value, at + room * 6, y, (n - room) * 6, Left, (t.dim, t.bg));
    cell_to(lcd, "]", at + n * 6, y, t.text);
}

fn cell_to(lcd: &mut impl Lcd, s: &str, x: i32, y: i32, c: Rgb565) -> i32 {
    let w = s.len() as i32 * 6;
    cell(lcd, s, x, y, w, Left, (c, theme::t().bg));
    x + w
}

/// A name in the terminal's own letters, twice as high, and twice as wide where that fits.
#[inline(never)]
fn banner(lcd: &mut impl Lcd, s: &str, (x, y, w, rows): (i32, i32, i32, i32), c: Rgb565) {
    let [a, b] = if s.len() as i32 * 12 > w && rows > 1 { lines(s, (w / 12) as usize, 999) } else { [s, ""] };
    for (k, s) in [a, b].into_iter().enumerate().take(rows as usize) {
        let kx = if s.len() as i32 * 12 > w { 1 } else { 2 };
        blocks(lcd, s, x, y + k as i32 * 20, w, (kx, 2), Left, (c, theme::t().bg));
    }
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    let (what, sc) = state(app, &v.snap);
    let (volt, vc) = volts(app, t.dim);
    let foot = H - 10;
    if v.has(STATUS | TITLE | LIVE) {
        // The bar at the bottom: green, as on every one of these.
        let c = if v.m.tx { t.alert } else { t.accent };
        let mut s = Str::new();
        if v.dual() {
            s.write_str("[DUAL] ").ok();
        } else {
            s.write_str(SIDES[i]).ok();
            s.write_str("* ").ok();
            s.write_str(SIDES[o]).ok();
            s.write_str(":").ok();
            s.write_str(title(app, &v.snap, o).as_str()).ok();
        }
        let w = what.as_str().len() as i32 * 6;
        fill(lcd, 0, foot, 1, 10, c);
        cell(lcd, s.as_str(), 1, foot, W - w - 5, Left, (t.bg, c));
        cell(lcd, what.as_str(), W - w - 4, foot, w, Left, if urgent(&v.snap) && !v.m.tx { (t.bg, sc) } else { (t.bg, c) });
        fill(lcd, W - 4, foot, 4, 10, c);
    }
    let sig = |k: usize| if v.m.live { v.glow(k, t.dim) } else { t.dim };
    if v.dual() {
        // Side by side on the wide screen, one above the other on the tall one.
        let (pw, ph) = if TALL { (W, 74) } else { (79, foot) };
        for k in 0..2 {
            let (x, y) = if TALL { (0, k as i32 * 75) } else { (k as i32 * 81, 0) };
            let side = &v.snap.sides[k];
            if v.has(BASE) && k == 1 {
                if TALL { fill(lcd, 0, y - 1, W, 1, t.line) } else { fill(lcd, x - 2, 0, 1, ph, t.line) }
            }
            if v.has(TITLE | LIVE) {
                let c = v.glow(k, if k == i { t.accent } else { t.dim });
                cell(lcd, tag(&v.snap, k).as_str(), x, y, 36, Left, (t.bg, c));
                cell(lcd, power(side), x + 42, y, pw - 42, if TALL { Left } else { Right }, (t.dim, t.bg));
                let s = title(app, &v.snap, k);
                banner(lcd, s.as_str(), (x + 1, y + 11, pw - 2, 2), if k == i { ink(&v.snap) } else { t.text });
                cell(lcd, under(v, k, &s).as_str(), x + 1, y + 52, 42, Left, (t.accent, t.bg));
                let (dx, dy) = if TALL { (50, 0) } else { (0, 11) };
                cell(lcd, shift(side), x + 1 + dx, y + 52 + dy, 18, Left, (t.dim, t.bg));
                cell(lcd, tone_text(side).as_str(), x + 25 + dx, y + 52 + dy, 36, Left, (t.dim, t.bg));
            }
            if v.has(TICK | LIVE | TITLE) && !TALL {
                let mut s = Str::new();
                s.write_str("LAST ").ok();
                s.write_str(ago(v, k).as_str()).ok();
                cell(lcd, s.as_str(), x + 1, y + 78, pw - 2, Left, (t.dim, t.bg));
            }
            if v.has(METER | LIVE) {
                let s = if v.m.side as usize == k { reading(&v.m) } else { Str::new() };
                load(lcd, "", (x + 1, y + if TALL { 63 } else { 92 }, if TALL { 126 } else { 78 }), (v.level(k), LEVELS), s.as_str(), sig(k));
            }
        }
        if v.has(STATUS) && !TALL {
            load(lcd, "BAT", (1, 106, 78), (app.battery_bars() as i32, 5), volt.as_str(), vc);
        } else if v.has(STATUS) {
            cell(lcd, volt.as_str(), W - 25, 0, 24, Right, (vc, t.bg));
        }
        return;
    }
    let side = &v.snap.sides[i];
    let w = W - 4;
    if v.has(METER | LIVE) {
        load(lcd, "SIG", (2, 1, w), (v.level(i), LEVELS), reading(&v.m).as_str(), sig(i));
    }
    if v.has(STATUS) {
        load(lcd, "BAT", (2, 11, w), (app.battery_bars() as i32, 5), volt.as_str(), volts(app, t.accent).1);
    }
    // The channel, and below it the log.
    let (rows, log) = if TALL { (2, 5) } else { (1, 4) };
    let y = 24;
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        banner(lcd, s.as_str(), (4, y, W - 8, rows), ink(&v.snap));
        let mut s = tag(&v.snap, i);
        s.write_str(" ").ok();
        s.write_str(mhz(side.hz, 5).as_str()).ok();
        let y = y + rows * 20 + 1;
        cell(lcd, s.as_str(), 4, y, if TALL { W - 8 } else { 96 }, Left, (t.accent, t.bg));
        let (mut s, tone) = (Str::new(), tone_text(side));
        for part in [power(side), shift(side), tone.as_str()] {
            s.write_str(part).ok();
            s.write_str(" ").ok();
        }
        if TALL {
            cell(lcd, s.as_str(), 4, y + 10, W - 8, Left, (t.dim, t.bg));
        } else {
            cell(lcd, power(side), W - 28, y, 24, Right, (t.dim, t.bg));
            cell(lcd, shift_by(side).as_str(), 40, y + 10, 42, Left, (t.dim, t.bg));
            cell(lcd, tone.as_str(), 100, y + 10, 36, Left, (t.dim, t.bg));
        }
    }
    if v.has(TICK | LIVE) {
        let top = y + rows * 20 + 22;
        let n = log - 1;
        for k in 0..n {
            let (who, from, to) = v.log[(n - 1 - k) as usize];
            let mut s = Str::new();
            let mut c = t.dim;
            let now = v.now.wrapping_sub(to) < 2 && k == n - 1 && v.m.live;
            if who != 0 {
                let long = to.wrapping_sub(from) + 1;
                if now { s.write_str("NOW ").ok(); } else { clock(&mut s, v.now.wrapping_sub(to).min(5999)); }
                while s.as_str().len() < 6 {
                    s.write_str(" ").ok();
                }
                s.write_str([" A HEARD ", " B HEARD ", " ME SENT "][who.min(3) as usize - 1]).ok();
                clock(&mut s, long.min(599));
                if now {
                    c = if who == 3 { t.alert } else { t.ok };
                }
            }
            cell(lcd, s.as_str(), if TALL { 1 } else { 4 }, top + k * 10, W - 8, Left, (c, t.bg));
        }
        // Waiting for a command.
        let y = top + n * 10;
        cell(lcd, "~$", if TALL { 1 } else { 4 }, y, 12, Left, (t.accent, t.bg));
        fill(lcd, if TALL { 19 } else { 22 }, y + 1, 5, 8, if v.now & 1 == 0 { t.text } else { t.bg });
    }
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
