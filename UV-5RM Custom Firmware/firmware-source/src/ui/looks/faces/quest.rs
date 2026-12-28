// Quest: a pocket role-playing game, in the middle of a fight. The channel is the enemy with
// the signal for its health; yours is the battery; and what you can do is A or B. With dual
// watch on there are two enemies.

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
fn frame(lcd: &mut impl Lcd, x: i32, y: i32, w: i32, h: i32) {
    let t = theme::t();
    fill(lcd, x, y, w, h, t.card);
    icons::draw_outline(lcd, Point::new(x, y), Size::new(w as u32, h as u32), t.text);
    icons::draw_outline(lcd, Point::new(x + 2, y + 2), Size::new(w as u32 - 4, h as u32 - 4), t.line);
}
fn panel_at(lcd: &mut impl Lcd, y: i32, h: i32) {
    frame(lcd, 2, y, W - 4, h);
}

fn gauge(lcd: &mut impl Lcd, x: i32, y: i32, w: i32, part: i32, of: i32, c: Rgb565) {
    let t = theme::t();
    fill(lcd, x, y, w, 7, t.text);
    fill(lcd, x + 1, y + 1, w - 2, 5, t.card);
    fill(lcd, x + 2, y + 2, (w - 4) * part.min(of) / of, 3, c);
}

/// An enemy's box: its name, and the signal.
#[inline(never)]
fn enemy(lcd: &mut impl Lcd, app: &app::App, v: &View, k: usize, (x, y, w, h): (i32, i32, i32, i32)) {
    let t = theme::t();
    if v.has(BASE) {
        frame(lcd, x, y, w, h);
        text(lcd, "HP", x + 6, y + h - 14, t.text);
    }
    if v.has(TITLE) {
        let s = title(app, &v.snap, k);
        let c = if k == v.main() { ink(&v.snap) } else { t.text };
        let (one, tall) = if h > 40 { (6, 24) } else { (12, h - 21) };
        let [a, b] = lines(s.as_str(), one, 999);
        if b.is_empty() {
            big(lcd, a, x + 6, y + 5, w - 11, 11, tall, if h > 40 { 3 } else { 2 }, Left, (c, t.card));
        } else {
            for (q, s) in [a, b].into_iter().enumerate() {
                big(lcd, s, x + 6, y + 5 + 13 * q as i32, w - 11, 9, 11, 2, Left, (c, t.card));
            }
            fill(lcd, x + 6, y + 16, w - 11, 2, t.card);
        }
    }
    if v.has(METER | LIVE) {
        let wide = w - 26 - if w > 80 { 32 } else { 0 };
        gauge(lcd, x + 20, y + h - 13, wide, v.level(k), LEVELS, if v.m.live { v.glow(k, t.dim) } else { t.dim });
        if w > 80 {
            let s = if v.m.side as usize == k { reading(&v.m) } else { Str::new() };
            cell(lcd, s.as_str(), x + w - 36, y + h - 14, 30, Right, (t.text, t.card));
        }
    }
}

/// A tower on the ground, with waves while it is heard.
fn tower(lcd: &mut impl Lcd, x: i32, land: i32, on: bool) {
    sprite(lcd, x, land - 39, 9, 3, &TOWER);
    if !on {
        sprite(lcd, x, land - 36, 9, 3, &[0, 0x100]);
    }
}

/// One line of the menu: the side, with the hand at the one that talks, and what is there.
#[inline(never)]
fn choice(lcd: &mut impl Lcd, app: &app::App, v: &View, k: usize, y: i32) {
    let t = theme::t();
    let at = if v.m.live { v.m.side as usize & 1 } else { v.main() };
    fill(lcd, 8, y, 7, 10, t.card);
    if at == k {
        for q in 0..7 {
            fill(lcd, 8, y + 1 + q, 1 + q.min(6 - q), 1, t.text);
        }
    }
    let side = &v.snap.sides[k];
    let (mut s, more) = (Str::new(), details(side));
    s.write_str(SIDES[k]).ok();
    s.write_str(" ").ok();
    if v.dual() || k == v.main() {
        s.write_str(mhz(side.hz, 3).as_str()).ok();
        s.write_str(" ").ok();
        // Without the power where that is too long.
        let more = more.as_str();
        let more = if TALL { more.split_once(' ').map_or(more, |(_, b)| b) } else { more };
        s.write_str(&more[..more.len().min(24 - s.as_str().len())]).ok();
    } else {
        s.write_str(title(app, &v.snap, k).as_str()).ok();
    }
    cell(lcd, s.as_str(), 16, y, W - 24, Left, (v.glow(k, t.text), t.card));
}

fn face(lcd: &mut impl Lcd, app: &app::App, v: &View, _: &[u8; HIST]) {
    let t = theme::t();
    let i = v.main();
    let (what, sc) = state(app, &v.snap);
    let (volt, vc) = volts(app, t.text);
    // The ground, which is the edge of the box for what is said.
    let land = if TALL { 112 } else { 84 };
    if v.has(BASE) {
        fill(lcd, 0, land - 2, W, 4, t.line);
        for x in 0..W / 13 {
            fill(lcd, 3 + x * 13, land - 5, 2, 3, t.line);
        }
        panel_at(lcd, land + 1, H - land - 2);
    }
    if v.dual() {
        for k in 0..2 {
            enemy(lcd, app, v, k, if TALL { (2, 2 + 35 * k as i32, W - 4, 33) } else { (2 + 79 * k as i32, 0, 77, 43) });
        }
    } else {
        enemy(lcd, app, v, i, if TALL { (2, 2, W - 4, 35) } else { (48, 2, 110, 33) });
        // Your own box, next to you.
        let (x, y, w) = if TALL { (50, 80, 76) } else { (54, 50, 64) };
        if v.has(BASE) {
            frame(lcd, x, y, w, 27);
        }
        if v.has(STATUS) {
            cell(lcd, what.as_str(), x + 5, y + 4, 42, Left, (if urgent(&v.snap) { sc } else { t.text }, t.card));
            gauge(lcd, x + 5, y + 15, w - 36, app.battery_bars() as i32, 4, vc);
            cell(lcd, volt.as_str(), x + w - 28, y + 14, 24, Right, (vc, t.card));
        }
    }
    if v.has(LIVE) {
        // You, and who you are up against.
        let (x, k) = if v.dual() { (W / 2 - 10, 2) } else { (14, 3) };
        let top = land - 2 - 16 * k;
        sprite(lcd, x, top, 10, k, &HERO);
        sprite(lcd, x - 3 * k, top - 2 * k + 2, 9, k, if v.m.tx { &TOWER[1..3] } else { &[0; 2] });
        if v.m.tx {
            sprite(lcd, x, top, 10, k, &HERO[..2]);
        }
        for q in 0..2 {
            if v.dual() || q == 0 {
                let x = if !v.dual() { if TALL { 94 } else { 126 } } else if q == 0 { 10 } else { W - 37 };
                tower(lcd, x, land - if !v.dual() && TALL { 34 } else { 2 }, v.heard_on(if v.dual() { q } else { i }));
            }
        }
        let mut s = Str::new();
        s.write_str(if v.m.tx { "You talk..." } else if v.m.live { SIDES[v.m.side as usize & 1] } else { "All quiet..." }).ok();
        if v.m.live && !v.m.tx {
            s.write_str(" calls you!").ok();
        }
        cell(lcd, s.as_str(), 8, land + 6, 74, Left, (if v.m.live { v.glow(v.m.side as usize & 1, t.dim) } else { t.dim }, t.card));
    }
    if v.dual() && v.has(STATUS) {
        let on = urgent(&v.snap);
        let s = if on { &what } else { &volt };
        cell(lcd, s.as_str(), W - 50, land + 6, 42, Right, (if on { sc } else { vc }, t.card));
    }
    if v.has(TITLE | LIVE) {
        let side = &v.snap.sides[i];
        if !v.dual() {
            cell(lcd, number(side).as_str(), W - 26, land + 6, 18, Right, (t.text, t.card));
        }
        let step = if TALL { 13 } else { 11 };
        choice(lcd, app, v, 0, land + 6 + step);
        choice(lcd, app, v, 1, land + 6 + 2 * step);
    }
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
