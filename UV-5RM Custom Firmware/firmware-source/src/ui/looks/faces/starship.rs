// Starship: a bridge console. The upper panel is one side and the lower one the other; the bars
// between them are the console's spine, with a bar for each of the last seconds.

const HIST: usize = if cfg!(feature = "uv21r-nrf") { 14 } else { 18 };
const TICKS: bool = true;
const CLEARS: bool = true;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, hist: &[u8; HIST]) {
    let t = theme::t();
    // The upper panel is always A. It is the larger one while you are on it.
    let rail = 28;
    let i = v.main();
    let mid = if v.dual() { H / 2 - 9 } else if i == 0 { H * 19 / 32 } else { H * 13 / 32 - 18 };
    let left = rail + 5;
    let w = W - left - 3;
    let colors = |k: usize| if k == i { t.accent } else { t.dim };
    if v.has(BASE) {
        // Two rails that bend into bars, with round corners outside and in.
        for (k, y, h, down) in [(0, 0, mid + 7, true), (1, mid + 11, H - mid - 11, false)] {
            let c = colors(k);
            let at = |n: i32| if down { y + h - 1 - n } else { y + n };
            fill(lcd, 0, y, rail, h, c);
            for n in 0..14 {
                // The circle's edge: 14 pixels outside, 7 inside.
                let inset = |r: i32, k: i32| (0..r).find(|&x| (r - x) * (r - x) + (r - k) * (r - k) <= r * r + r).unwrap_or(r);
                fill(lcd, 0, at(n), inset(14, n), 1, t.bg);
                if n < 7 {
                    fill(lcd, rail, at(n), W * 5 / 10 - rail, 1, c);
                    fill(lcd, W * 5 / 10 + 3, at(n), W * 2 / 10, 1, t.warn);
                    fill(lcd, W * 7 / 10 + 6, at(n), W * 3 / 10, 1, if down { t.dim } else { t.accent });
                } else {
                    fill(lcd, rail, at(n), inset(7, n - 7), 1, c);
                }
            }
        }
    }
    for k in 0..2 {
        let side = &v.snap.sides[k];
        let (main, c) = (k == i, colors(k));
        let large = main || v.dual();
        let (y, h) = if k == 0 { (0, mid - 4) } else { (mid + 22, H - mid - 22) };
        if v.has(TITLE | LIVE) {
            // The rail's keys, with black between them, from the outer end.
            let end = |n: i32, high: i32| if k == 0 { n * 14 } else { H - n * 14 - high };
            let on = if v.m.tx && main { "TX" } else if v.heard_on(k) { "RX" } else { "" };
            let on_c = v.glow(k, c);
            for (n, s, bg) in [(0, SIDES[k], c), (1, number(side).as_str(), c), (2, on, on_c)] {
                let (n, y) = (n as i32, end(n as i32, 12));
                if n == 2 && h < 44 {
                    continue;
                }
                fill(lcd, 0, y, rail, 12, bg);
                cell(lcd, s, 3, y + 1, rail - 6, Right, (t.bg, bg));
                fill(lcd, 0, end(n, 14) + if k == 0 { 12 } else { 0 }, rail, 2, t.bg);
            }
            let s = title(app, &v.snap, k);
            let c = v.glow(k, if main && typing(&v.snap) { t.warn } else { c });
            if !large {
                big(lcd, s.as_str(), left, y + (h - 16) / 2, w, 12, 15, 2, Left, (c, t.bg));
            } else {
                let two = lines(s.as_str(), if TALL { 7 } else { 12 }, w);
                let high = if TALL { if v.dual() { 34 } else { 44 } } else { if v.dual() { 25 } else { 30 } };
                name(lcd, two, (left, y + 3, w, high), 17, 3, Left, (c, t.bg));
                let y = y + high + 7;
                cell(lcd, under(v, k, &title(app, &v.snap, k)).as_str(), left, y, 42, Left, (t.text, t.bg));
                let (mut s, by) = (tone_text(side), shift(side));
                s.write_str(" ").ok();
                s.write_str(by).ok();
                cell(lcd, s.as_str(), left + 48, y, w - 48, Left, (t.warn, t.bg));
            }
        }
        if v.has(TITLE | STATUS | METER) && main && !v.dual() {
            // What only the side in use has room for.
            let y = y + h - if k == 0 { 13 } else { 11 };
            let (s, sc) = state(app, &v.snap);
            cell(lcd, power(side), left, y, 24, Left, (t.dim, t.bg));
            cell(lcd, s.as_str(), left + 30, y, 42, Left, (sc, t.bg));
            if !TALL {
                cell(lcd, reading(&v.m).as_str(), W - 63, y, 30, Right, (t.text, t.bg));
            }
            let (s, c) = volts(app, t.dim);
            cell(lcd, s.as_str(), W - 27, y, 24, Right, (c, t.bg));
        }
    }
    if v.has(TICK | METER | BASE) {
        // Over the right end of the bars.
        let x0 = W - HIST as i32 * 3 - 2;
        let (y, h) = (mid - 2, 22);
        for k in 0..HIST {
            let n = 1 + hist[(v.now as usize + 1 + k) % HIST] as i32 * (h - 1) / LEVELS;
            let x = x0 + k as i32 * 3;
            fill(lcd, x - 1, y, 3, h, t.bg);
            fill(lcd, x, y + (h - n) / 2, 2, n, [t.accent, t.warn, t.dim][k % 3]);
        }
        fill(lcd, W - 2, y, 2, h, t.bg);
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 13), top: 16, row: 14, gap: 1, left: 19, right: 8, foot: 0, big: false, wheel: false, round: false, edge: (5, 0, 0, 0) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    round(lcd, 0, 0, W, 13, t.accent);
    fill(lcd, 0, 8, 12, 8, t.accent);
    (t.bg, t.bg, t.accent)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, k: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    if away.is_some() {
        fill(lcd, 0, y + 1, 12, 13, [t.dim, t.warn, t.accent][k as usize % 3]);
    }
    if away == Some(0) {
        round(lcd, 15, y, W - 15, 13, t.accent);
        (t.bg, t.bg, t.accent)
    } else {
        (t.accent, t.dim, t.bg)
    }
}
