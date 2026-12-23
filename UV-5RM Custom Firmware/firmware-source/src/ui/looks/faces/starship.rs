// Starship: a bridge console, with a bar for each of the last seconds.

const HIST: usize = if cfg!(feature = "uv21r-nrf") { 12 } else { 15 };
const TICKS: bool = true;
const CLEARS: bool = true;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, hist: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    let (rail, mid) = if TALL { (24, 60) } else { (28, 50) };
    let left = rail + 6;
    let w = W - left - 4;
    if v.has(BASE) {
        // Two rails that bend into bars, with round corners outside and in.
        for (y, h, down, c) in [(0, mid - 3, true, t.accent), (mid, H - mid, false, t.dim)] {
            let at = |k: i32| if down { y + h - 1 - k } else { y + k };
            fill(lcd, 0, y, rail, h, c);
            for k in 0..12 {
                // The circle's edge: 12 pixels outside, 6 inside.
                let inset = |r: i32, k: i32| (0..r).find(|&x| (r - x) * (r - x) + (r - k) * (r - k) <= r * r + r).unwrap_or(r);
                fill(lcd, 0, at(k), inset(12, k), 1, t.bg);
                if k < 7 {
                    fill(lcd, rail, at(k), W * 6 / 10 - rail, 1, c);
                    fill(lcd, W * 6 / 10 + 3, at(k), W * 4 / 10 - 3, 1, if down { t.warn } else { t.accent });
                } else {
                    fill(lcd, rail, at(k), inset(6, k - 7), 1, c);
                }
            }
        }
        fill(lcd, 0, 15, rail, 2, t.bg);
        fill(lcd, 0, mid + 34, rail, 2, t.bg);
    }
    if v.has(STATUS) {
        let on = if v.m.tx { "TX" } else if v.m.live { "RX" } else { "--" };
        cell(lcd, SIDES[i], 4, 3, rail - 6, Right, (t.bg, t.accent));
        cell(lcd, number(side).as_str(), 2, 21, rail - 4, Right, (t.bg, t.accent));
        cell(lcd, on, 4, mid + 20, rail - 6, Right, (t.bg, t.dim));
        // The four letters of HIGH would go from edge to edge.
        cell(lcd, if side.power == Power::High { "HI" } else { power(side) }, 0, mid + 40, rail.max(27) - 3, Right, (t.bg, t.dim));
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), left, H - if TALL { 32 } else { 28 }, 48, Left, (c, t.bg));
        let (s, c) = volts(app, t.dim);
        cell(lcd, s.as_str(), W - 32, H - if TALL { 32 } else { 28 }, 30, Right, (c, t.bg));
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, i);
        let c = if typing(&v.snap) { t.warn } else { t.accent };
        let area = if TALL { (left, 3, w, 42) } else { (left, 5, w, 28) };
        name(lcd, lines(s.as_str(), if TALL { 6 } else { 12 }, w), area, 18, 3, Left, (c, t.bg));
        cell(lcd, mhz(side.hz, 3).as_str(), left, mid + 11, 44, Left, (t.text, t.bg));
        // The tone and the shift on buttons.
        let mut s: Str = Str::new();
        tones(&mut s, side);
        let by = shift_by(side);
        let y = mid + if TALL { 54 } else { 38 };
        let half = if TALL { 47 } else { 60 };
        for (x, w, s, none, c) in [(left, half, s.as_str(), "NO TONE", t.warn), (left + half + 3, w - half - 3, by.as_str(), if TALL { "SMPLX" } else { "SIMPLEX" }, t.accent)] {
            let s = if s.is_empty() { none } else { s };
            round(lcd, x, y, w, 11, c);
            text(lcd, s, x + (w - s.len() as i32 * 6 + 1) / 2, y + 1, t.bg);
        }
    }
    if v.has(METER) {
        cell(lcd, reading(&v.m).as_str(), W - 40, mid + 11, 38, Right, (t.text, t.bg));
    }
    if v.has(TICK | METER) {
        let (y, h) = if TALL { (mid + 24, 26) } else { (mid + 22, 14) };
        for k in 0..HIST {
            let n = 1 + hist[(v.now as usize + 1 + k) % HIST] as i32 * (h - 1) / LEVELS;
            let x = left + k as i32 * 8;
            fill(lcd, x, y, 6, h - n, t.bg);
            fill(lcd, x, y + h - n, 6, n, [t.accent, t.warn, t.dim][k % 3]);
        }
    }
    other(lcd, app, v, left, H - 16, w, t.bg);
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
