// Carousel: a wheel on the left edge with the channels around it, as the up and down keys
// turn it. Its rim is the signal, its hub has the battery, and the other side is on a tab.

const HIST: usize = 1;
const TICKS: bool = false;
const CLEARS: bool = true;

type Wheel = [Str; 4];

/// The two before and the two after the channel or frequency in use, as the up and
/// down keys would find them. One is left out where they would be back at the start.
#[inline(never)]
fn wheel(app: &mut app::App) -> Wheel {
    use crate::flash_map::{addr, Channel};
    let mut out = [Str::new(); 4];
    let i = app.master_index();
    for (k, s) in out.iter_mut().enumerate() {
        let (up, clicks) = if k < 2 { (false, 2 - k) } else { (true, k - 1) };
        if !app.side_is_channel_mode(i) {
            let by = app.side_step_hz(i) * clicks as u32;
            let hz = app.side_freq_hz(i);
            freq_text(s, if up { hz.saturating_add(by) } else { hz.saturating_sub(by) }, 5);
            continue;
        }
        let start = app.side_channel_num(i);
        let (mut n, mut left) = (start, clicks);
        while left > 0 {
            n = if up { (n + 1) % 1000 } else { (n + 999) % 1000 };
            if n == start {
                break;
            }
            // An empty channel is all ones; its first bytes are enough to tell.
            let at = addr::CHAN_ADDR + n as u32 * addr::CHAN_SIZE;
            let mut head = [0u8; 4];
            app.storage_mut().read_raw(at, &mut head);
            if head == [0xFF; 4] || !app.mode_has_channel(n) {
                continue;
            }
            left -= 1;
            if left == 0 {
                let mut buf = [0u8; addr::CHAN_SIZE as usize];
                app.storage_mut().read_raw(at, &mut buf);
                let ch = Channel::from_bytes(&buf);
                num(s, n as u32 + 1, 3);
                s.write_str(" ").ok();
                let end = ch.name.iter().position(|&b| b == 0 || b == 0xFF).unwrap_or(ch.name.len());
                if end == 0 || app.channel_display_mode() == ChannelDisplayMode::Frequency {
                    freq_text(s, ch.rx_freq_deci_hz() * 10, 3);
                } else {
                    s.write_str(ascii(&ch.name[..end])).ok();
                }
            }
        }
    }
    out
}

/// The wheel's middle and how large it is: most of it is off the screen.
const WHEEL: (i32, i32, i32) = if TALL { (-54, 80, 86) } else { (-58, 64, 92) };

/// Where its rim is in a row.
fn rim(y: i32) -> i32 {
    let (cx, cy, r) = WHEEL;
    let d = r * r - (y - cy) * (y - cy);
    (0..=r).rev().find(|k| k * k <= d).unwrap_or(0) + cx
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let (i, o) = (v.main(), 1 - v.main());
    let side = &v.snap.sides[i];
    // The selected one's card, and the four around it.
    let (y, h, rows) = if TALL { (54, 54, [22, 38, 113, 130]) } else { (41, 46, [16, 28, 90, 105]) };
    let c = if typing(&v.snap) { t.warn } else { v.glow(i, t.accent) };
    if v.has(BASE) {
        for y in 0..H {
            let x = rim(y);
            fill(lcd, 0, y, x - 8, 1, t.card);
            fill(lcd, x - 8, y, 1, 1, t.line);
        }
    }
    if v.has(METER | LIVE) {
        // The rim: a tooth for each step of the signal, from the bottom to the top.
        let n = H / 4;
        let lit = if v.m.live { v.glow(v.m.side as usize & 1, t.dim) } else { t.dim };
        for k in 0..n {
            let on = k * LEVELS < v.m.level as i32 * n;
            for y in H - 4 * k - 3..H - 4 * k {
                fill(lcd, rim(y) - 6, y, 6, 1, if on { lit } else { t.card_hi });
            }
        }
    }
    if v.has(STATUS) {
        let (s, sc) = volts(app, t.text);
        let y = H / 2 - 11;
        cell(lcd, &s.as_str()[..3], 2, y, 18, Mid, (sc, t.card));
        let (s, sc) = state(app, &v.snap);
        // While you talk, the time is enough.
        cell(lcd, s.as_str(), 0, y + 12, 24, Mid, (sc, t.card));
    }
    if v.has(TITLE) {
        for (k, s) in v.wheel.iter().enumerate() {
            let near = k == 1 || k == 2;
            let x = rim(rows[k] + 5) + if near { 6 } else { 4 };
            let x = x.max(5);
            if near {
                big(lcd, s.as_str(), x, rows[k], W - x - 2, 8, 11, 2, Left, (t.text, t.bg));
            } else {
                cell(lcd, s.as_str(), x, rows[k], W - x, Left, (t.dim, t.bg));
            }
        }
    }
    let x = rim(H / 2) + 4;
    if v.has(TITLE | LIVE) {
        // It goes off the screen on the right, and points at the wheel.
        fill(lcd, x + 5, y, W - x - 5, h, c);
        for k in 0..h {
            let in_ = ((k - h / 2).abs() / 4).min(5);
            fill(lcd, x, y + k, in_, 1, t.bg);
            fill(lcd, x + in_, y + k, 5 - in_, 1, c);
        }
        let s = title(app, &v.snap, i);
        let (tx, w) = (x + 8, W - x - 10);
        let high = if TALL { 27 } else { 19 };
        name(lcd, lines(s.as_str(), if TALL { 7 } else { 12 }, 999), (tx, y + 3, w, high), 14, if TALL { 2 } else { 3 }, Left, (t.bg, c));
        let mut n = number(side);
        n.write_str(" ").ok();
        n.write_str(under(v, i, &s).as_str()).ok();
        cell(lcd, if s == mhz(side.hz, 3) { "VFO" } else { n.as_str() }, tx, y + h - 22, 66, Left, (t.bg, c));
        cell(lcd, details(side).as_str(), tx, y + h - 12, w, Left, (t.bg, c));
    }
    if v.has(TITLE | LIVE) {
        // The other side's tab hangs from the top edge.
        let s = title(app, &v.snap, o);
        let c = v.glow(o, if v.dual() { t.text } else { t.line });
        let ink = if v.dual() || v.heard_on(o) { t.bg } else { t.text };
        let w = s.as_str().len() as i32 * 6 + 20;
        let x = W - w - 4;
        fill(lcd, 28, 0, x - 28, 15, t.bg);
        fill(lcd, x, 10, w, 4, t.bg);
        round(lcd, x, -5, w, 19, c);
        fill(lcd, x, 0, w, 1, c);
        text(lcd, SIDES[o], x + 5, 2, ink);
        text(lcd, s.as_str(), x + 15, 2, ink);
    }
}

pub(super) const MENU: Menu = Menu { title: (0, 14), top: 15, row: 16, gap: 0, left: 9, right: 9, foot: 0, big: false, wheel: true, round: true, edge: (1, 1, 1, 1) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    (t.accent, t.dim, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, _: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    match away {
        Some(0) => {
            round(lcd, 3, y, W - 6, 16, t.accent);
            (t.bg, t.bg, t.accent)
        }
        // Those next to it stand out too, as on its wheel.
        Some(-1 | 1) => (t.text, t.text, t.bg),
        _ => (t.dim, t.dim, t.bg),
    }
}
