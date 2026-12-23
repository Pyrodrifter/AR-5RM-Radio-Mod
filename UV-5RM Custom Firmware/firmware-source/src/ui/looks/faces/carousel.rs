// Carousel: a wheel of channels, with what is one and two clicks up and down in view.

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

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    // The card, the name on it, and the four around it.
    let (y, h, high, rows) = if TALL { (54, 53, 22, [20, 36, 112, 130]) } else { (38, 47, 17, [13, 25, 88, 100]) };
    let c = if typing(&v.snap) { t.warn } else if v.m.tx { t.alert } else if v.m.live { t.ok } else { t.accent };
    if v.has(STATUS) {
        let (s, sc) = state(app, &v.snap);
        cell(lcd, SIDES[i], 5, 2, 8, Left, (t.accent, t.bg));
        cell(lcd, s.as_str(), 17, 2, 42, Left, (sc, t.bg));
        let (s, sc) = volts(app, t.dim);
        cell(lcd, s.as_str(), W - 29, 2, 24, Right, (sc, t.bg));
    }
    if v.has(TITLE) {
        for (k, s) in v.wheel.iter().enumerate() {
            if k == 0 || k == 3 {
                cell(lcd, s.as_str(), 13, rows[k], W - 26, Left, (t.dim, t.bg));
            } else {
                big(lcd, s.as_str(), 9, rows[k], W - 18, 8, 11, 2, Left, (t.text, t.bg));
            }
        }
    }
    if v.has(TITLE | LIVE) {
        round(lcd, 3, y, W - 6, h, c);
        let s = title(app, &v.snap, i);
        big(lcd, s.as_str(), 9, y + 5, W - 18, 14, high, 3, Left, (t.bg, c));
        let mut s = number(side);
        s.write_str(" ").ok();
        s.write_str(mhz(side.hz, 5).as_str()).ok();
        cell(lcd, s.as_str(), 9, y + h - 23, 78, Left, (t.bg, c));
        cell(lcd, details(side).as_str(), 9, y + h - 12, 78, Left, (t.bg, c));
    }
    if v.has(METER | TITLE) {
        cell(lcd, reading(&v.m).as_str(), W - 40, y + h - 12, 30, Right, (t.bg, c));
        for k in 0..5 {
            let on = v.m.level as i32 * 5 > k * LEVELS;
            fill(lcd, W - 29 + k * 4, y + h - 17 - k * 2, 3, 3 + k * 2, if on { t.bg } else { blend(c, t.bg, 4) });
        }
    }
    other(lcd, app, v, 9, H - 15, W - 18, t.bg);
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
