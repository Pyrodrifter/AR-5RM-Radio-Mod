// Cockpit: everything at once, with a graph of the signal over the last two minutes.

const HIST: usize = W as usize - 4;
const TICKS: bool = true;
const CLEARS: bool = true;

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, hist: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let side = &v.snap.sides[i];
    let (graph, graph_h) = if TALL { (108, 34) } else { (91, 20) };
    if v.has(BASE) {
        fill(lcd, 0, 0, W, 11, t.card);
        fill(lcd, 0, H - 16, W, 16, t.card);
    }
    if v.has(STATUS) {
        cell(lcd, tag(&v.snap, i).as_str(), 2, 1, 36, Left, (t.accent, t.card));
        let (s, c) = state(app, &v.snap);
        cell(lcd, s.as_str(), 38, 1, 48, Left, (c, t.card));
        let (s, c) = volts(app, t.ok);
        cell(lcd, s.as_str(), W - 32, 1, 30, Right, (c, t.card));
    }
    if v.has(TITLE) {
        let typed = v.snap.freq_input_len > 0;
        let s = title(app, &v.snap, i);
        let hz = mhz(side.hz, 3);
        cell(lcd, if typed { "TYPING" } else { s.as_str() }, 2, 13, W - 48, Left, (t.accent, t.bg));
        big(lcd, if typed { s.as_str() } else { hz.as_str() }, 2, 25, W - 4, 20, 21, 2, Left, (if typed { t.warn } else { t.text }, t.bg));
        let (mut rx, mut tx): (Str, Str) = (Str::new(), Str::new());
        rx.write_str("R").ok();
        tone(&mut rx, side.rx_tone);
        tx.write_str("T").ok();
        tone(&mut tx, side.tx_tone);
        for (s, tone) in [(&mut rx, side.rx_tone), (&mut tx, side.tx_tone)] {
            if tone == SubAudio::None {
                s.write_str(" --").ok();
            }
        }
        let (send, by) = (mhz(side.tx_hz, 3), shift_by(side));
        let mode = match side.modulation {
            Modulation::Fm => if side.wide { "FM W" } else { "FM N" },
            Modulation::Am => "AM",
            Modulation::Usb => "USB",
            _ => "CW",
        };
        let cells = [
            (send.as_str(), t.alert), (if by.as_str().is_empty() { "SIMPLEX" } else { by.as_str() }, t.text), (power(side), t.warn),
            (rx.as_str(), t.text), (tx.as_str(), t.text), (mode, t.text),
        ];
        // In two columns, the tones side by side.
        let order = if TALL { [0, 1, 3, 4, 2, 5] } else { [0, 1, 2, 3, 4, 5] };
        let columns = if TALL { 2 } else { 3 };
        let w = W / columns;
        for (k, at) in order.into_iter().enumerate() {
            let (s, c) = cells[at];
            let (x, y) = (k as i32 % columns * w + 1, 59 + k as i32 / columns * 15);
            fill(lcd, x, y, w - 2, 14, t.card);
            text(lcd, s, x + 4, y + 2, c);
        }
    }
    if v.has(METER) {
        cell(lcd, reading(&v.m).as_str(), W - 44, 13, 42, Right, (t.dim, t.bg));
        let w = (W - 4) / LEVELS;
        for k in 0..LEVELS {
            let lit = if !v.m.live { t.dim } else if k >= 9 || v.m.tx { t.alert } else { t.ok };
            fill(lcd, 2 + k * w, 49, w - 1, 7, if k < v.m.level as i32 { lit } else { t.card_hi });
        }
    }
    // Only this second's column and the cursor ahead of it, except the first time.
    let now = v.now as usize % HIST;
    for x in 0..HIST {
        if v.has(BASE) || x == now {
            let h = hist[x] as i32 * graph_h / LEVELS;
            fill(lcd, 2 + x as i32, graph, 1, graph_h - h, t.card);
            fill(lcd, 2 + x as i32, graph + graph_h - h, 1, h, t.ok);
        }
    }
    fill(lcd, 2 + ((now + 1) % HIST) as i32, graph, 1, graph_h, t.accent);
    other(lcd, app, v, 2, H - 15, W - 4, t.card);
}

pub(super) const MENU: Menu = Menu { title: (0, 13), top: 15, row: 14, gap: 1, left: 22, right: 5, foot: 0, big: false, wheel: false, round: false, edge: (3, 0, 0, 0) };
pub(super) fn menu_base(_: &mut impl Lcd) {}

pub(super) fn menu_title(lcd: &mut impl Lcd, _: i32) -> Inks {
    let t = theme::t();
    fill(lcd, 0, 0, W, MENU.title.1, t.bg);
    fill(lcd, 0, 13, W, 1, t.accent);
    (t.accent, t.dim, t.bg)
}

pub(super) fn menu_row(lcd: &mut impl Lcd, y: i32, k: i32, away: Option<i32>) -> Inks {
    let t = theme::t();
    fill(lcd, 0, y, W, MENU.row, t.bg);
    let Some(away) = away else { return (t.dim, t.dim, t.bg) };
    // Its number, and the row itself, in two boxes.
    let (a, b, c) = if away == 0 { (t.accent, t.card_hi, t.accent) } else { (t.card, t.card, t.text) };
    let mut s = Str::new();
    num(&mut s, k as u32 + 1, 2);
    fill(lcd, 0, y, 17, 13, a);
    text(lcd, s.as_str(), 3, y + 2, if away == 0 { t.bg } else { t.dim });
    fill(lcd, 18, y, W - 18, 13, b);
    (c, if away == 0 { t.accent } else { t.dim }, b)
}
