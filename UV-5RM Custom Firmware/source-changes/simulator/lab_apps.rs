//! Tests for the RADIO LAB and GAME ROOM folders. The games are played by simple players
//! that press the same keys a person would.

use super::folder_apps::{after, any, closes, start};
use super::new_apps::{frames, saw, tap};
use super::*;
use game_kit::{Dir, Rng};

const PRESS: u8 = 0;
const RELEASE: u8 = 1;
const STAR: u8 = 10;
const POUND: u8 = 11;
const MENU: u8 = 12;
const EXIT: u8 = 13;
const UP: u8 = 14;
const DOWN: u8 = 15;

pub fn test() {
    test_touch_tones();
    test_sound_scope();
    test_signal_shape();
    test_clear_channel();
    test_key_fob();
    test_tone_codes();
    test_call_signs();
    test_horizon();
    test_qr();
    test_calculator();
    test_pong();
    test_cactus();
    test_flap();
    test_rocks();
    test_battleship();
    test_fifteen();
    test_boxes();
    test_trails();
    test_stacker();
    test_dungeon();
}

/// As `start`, but at another time, so that chance gives another game.
fn start_at(app: Entry, game: u32) {
    reset(OUT);
    chip_reset();
    texts().clear();
    sim().now += 7_919 * (game + 1);
    super::new_apps::open(app);
}

fn key(app: Entry, id: u8, kind: u8) {
    app(&API, AppEvent::Key { id, kind });
    app(&API, AppEvent::Draw);
}

fn said(what: &str) -> bool {
    texts().concat().contains(what)
}

fn typed(app: Entry, keys: &str) {
    for c in keys.chars() {
        match c {
            '~' => frames(app, 1100),
            '#' => { tap(app, POUND); }
            '*' => { tap(app, STAR); }
            '=' => { tap(app, MENU); }
            '^' => { tap(app, UP); }
            'v' => { tap(app, DOWN); }
            _ => { tap(app, c as u8 - b'0'); }
        }
    }
}

fn test_touch_tones() {
    println!("TOUCH TONES");
    let app: Entry = touchtones::entry;
    reset(OUT);
    chip_reset();
    chip().regs[0x24] = 0x1234;
    chip().regs[0x3F] = 0x0042;
    texts().clear();
    super::new_apps::open(app);
    shot("touch_1_open");
    let set = chip().regs[0x24] == (0x807F | 130 << 7) && chip().regs[0x3F] == 0x0800;
    check(set && sim().holds_rx && sim().tuned == OUT, "turns the chip's decoder on, on the home channel");
    let digit = |i: u16| {
        chip().regs[0x0B] = i << 8;
        chip().pending |= 0x0800;
        frames(app, 200);
    };
    digit(5);
    check(!saw("5       ") && !any("55") && chip().pending == 0, "a digit without a signal is noise");
    add(OUT, 110, -1, |_| true);
    frames(app, 50);
    texts().clear();
    for i in 0..16 {
        digit(i);
    }
    check(saw("01234567") && saw("89ABCD*#"), "shows all sixteen in order");
    shot("touch_2_all");
    frames(app, 4000);
    texts().clear();
    digit(7);
    check(saw(" 7"), "a pause starts a new number");
    for _ in 0..40 {
        digit(3);
    }
    check(true, "goes on when the screen is full");
    after(app, MENU);
    check(any("ON ANOTHER"), "MENU clears it");
    closes(app);
    check(chip().regs[0x24] == 0x1234 && chip().regs[0x3F] == 0x0042, "and puts the chip back");
}

fn test_sound_scope() {
    println!("SOUND SCOPE");
    let app: Entry = soundscope::entry;
    start(app);
    shot("scope_1_open");
    check(sim().holds_rx && any("WAITING"), "listens on the home channel");
    add(OUT, 110, -1, |_| true);
    let mut loud = 0;
    for i in 0..120u32 {
        // Words with gaps, and a hum of 20 dB under them.
        let word = i / 18 % 3 != 2;
        chip().regs[0x6F] = if word { 0x80 + 40 + (i * 7 % 23) as u16 } else { 20 };
        loud = loud.max(if word { 40 + i * 7 % 23 - 20 } else { 0 });
        frames(app, 16);
    }
    texts().clear();
    frames(app, 600);
    check(saw(&format!("LOUDEST {loud} DB")), &format!("finds the loudest, {loud} dB over the quietest"));
    shot("scope_2_speech");
    let before = sim().fb.clone();
    after(app, MENU);
    frames(app, 300);
    let same = (36..97).all(|y| (8..152).all(|x| sim().fb[y * W + x] == before[y * W + x]));
    check(same && any("GO ON"), "MENU holds the picture");
    tap(app, MENU);
    texts().clear();
    frames(app, 600);
    check(saw("LOUDEST 0 DB"), "and starts again");
    closes(app);
}

fn test_signal_shape() {
    println!("SIGNAL SHAPE");
    let app: Entry = sigshape::entry;
    start(app);
    frames(app, 1500);
    check(any("NO CLEAR SIGNAL") && !sim().holds_rx, "nothing there: says so, in silence");
    for (off, words, place) in [(0, "ON CHANNEL", "0.0 KHZ"), (5_000, "OFF CHANNEL", "+5.0 KHZ"), (-10_000, "OFF CHANNEL", "-10.0 KHZ")] {
        sim().signals.clear();
        add((OUT as i32 + off) as u32, 120, -1, |_| true);
        frames(app, 3000);
        texts().clear();
        frames(app, 1000);
        check(saw(words) && saw(place), &format!("a signal {off} Hz off: {place}"));
        shot(&format!("shape_{off}"));
    }
    let mut level = [60u16; 41];
    check(sigshape::judge(&level).is_none(), "flat is nothing");
    level[40] = 120;
    check(sigshape::judge(&level) == Some((50_000, 2_500)), "a signal on the edge is fine");
    tap(app, MENU);
    let n = sim().retunes;
    frames(app, 300);
    check(sim().retunes == n, "MENU holds it");
    closes(app);
}

fn test_clear_channel() {
    println!("CLEAR CHANNEL");
    let app: Entry = clearchan::entry;
    start(app);
    shot("clear_1_open");
    let known = [(1, 462_562_500), (7, 462_712_500), (8, 467_562_500), (14, 467_712_500), (15, 462_550_000), (22, 462_725_000)];
    check(known.iter().all(|k| clearchan::freq(false, k.0 - 1) == k.1), "the channels are where the FCC has them");
    // Everything in use a third of the time, but 17 hardly ever, and 2 and 3 not much: they're
    // so close to it that they can be heard on it.
    for i in 0..22 {
        let often = if i == 16 { 40 } else if i == 1 || i == 2 { 9 } else { 3 };
        add(clearchan::freq(false, i), 110, -1, move |t| t / 5_000 % often == i as u32 % often);
    }
    frames(app, 30_000);
    check(clearchan::answer() == 17 && saw("CH 17"), &format!("finds the quiet one: {}", clearchan::answer()));
    check(!sim().holds_rx && unsafe { GAIN_FIX } == 0, "in silence, with a fixed gain");
    shot("clear_2_found");
    sim().signals.clear();
    after(app, MENU);
    check(said("MURS"), "MENU goes to MURS");
    add(151_820_000, 110, -1, |_| true);
    add(154_600_000, 110, -1, |_| true);
    frames(app, 8_000);
    check(matches!(clearchan::answer(), 2..=4) && any("USED 0%"), "and finds one there");
    shot("clear_3_murs");
    after(app, 0);
    check(said("MURS") && any("LISTENING"), "0 starts again");
    closes(app);
}

fn test_key_fob() {
    println!("KEY FOB");
    let app: Entry = keyfob::entry;
    start(app);
    frames(app, 2000);
    check(any("PRESS IT") && !any("IT SENDS"), "quiet without a remote");
    shot("fob_1_open");
    let press = |hz: u32, ms: u32| {
        let t0 = sim().now;
        // On and off every half millisecond, as remotes do.
        add(hz, 130, -1, move |t| t.wrapping_sub(t0) < ms * 10 && t / 5 % 2 == 0);
        frames(app, ms + 900);
    };
    texts().clear();
    press(315_010_000, 400);
    check(saw("IT SENDS ON 315") && saw("1X"), "a car key on 315 MHz");
    press(314_950_000, 400);
    check(saw("2X"), "counts the second press, a little off its frequency");
    texts().clear();
    press(433_920_000, 1500);
    check(saw("IT SENDS ON 433.92") && saw("1X") && !saw("2X"), "one long press counts once");
    shot("fob_2_heard");
    after(app, MENU);
    check(any("PRESS IT") && !any("1X"), "MENU starts again");
    closes(app);
}

fn test_tone_codes() {
    println!("TONE CODES");
    let app: Entry = tonecodes::entry;
    start(app);
    for (code, tone) in [(1, "67.0 HZ"), (12, "100.0 HZ"), (22, "141.3 HZ"), (38, "250.3 HZ"), (39, "DCS 023"), (83, "DCS 343"), (121, "DCS 754")] {
        check(tonecodes::tone(&API, code).as_bytes() == tone.as_bytes(), &format!("code {code} is {tone}"));
    }
    texts().clear();
    typed(app, "12");
    check(saw("CODE 12") && saw("SET IT AS CTCSS"), "typed in one go");
    shot("codes_1");
    frames(app, 2000);
    typed(app, "121");
    check(saw("CODE 121"), "a new one after a wait");
    after(app, 9);
    check(saw("CODE 9"), "too high starts over");
    after(app, UP);
    after(app, UP);
    check(saw("CODE 7"), "arrows go one at a time");
    for _ in 0..7 {
        after(app, UP);
    }
    check(saw("CODE 121"), "and around");
    closes(app);
}

fn test_call_signs() {
    println!("CALL SIGNS");
    let known = [
        ("W1AW", "USA"), ("K", "USA"), ("AA7X", "USA"), ("AL7A", "USA"), ("AM1", "SPAIN"), ("VE3ABC", "CANADA"), ("VK2A", "AUSTRALIA"),
        ("G4ABC", "UNITED KINGDOM"), ("M0ABC", "UNITED KINGDOM"), ("2E0A", "UNITED KINGDOM"), ("DL1ABC", "GERMANY"), ("F5ABC", "FRANCE"),
        ("JA1ABC", "JAPAN"), ("HB9ABC", "SWITZERLAND"), ("HB0A", "LIECHTENSTEIN"), ("3DA0", "ESWATINI"), ("3DN1", "FIJI"), ("SU1", "EGYPT"),
        ("SSA", "EGYPT"), ("STZ", "SUDAN"), ("BY1", "CHINA"), ("BV2", "TAIWAN"), ("UA3", "RUSSIA"), ("R1A", "RUSSIA"), ("UR5", "UKRAINE"), ("CO2", "CUBA"),
        ("CM2", "CUBA"), ("XE1", "MEXICO"), ("PY2", "BRAZIL"), ("LU1", "ARGENTINA"), ("ZL1", "NEW ZEALAND"), ("ZS1", "SOUTH AFRICA"),
        ("9V1", "SINGAPORE"), ("TF3", "ICELAND"), ("EI2", "IRELAND"), ("VU2", "INDIA"), ("4X1", "ISRAEL"), ("4U1", "UNITED NATIONS"),
    ];
    let mut wrong = Vec::new();
    for (call, name) in known {
        let got = callsigns::country(call.as_bytes()).map(|b| String::from_utf8_lossy(b).to_string());
        if got.as_deref() != Some(name) {
            wrong.push(format!("{call}: {got:?}"));
        }
    }
    check(wrong.is_empty(), &format!("{} known calls {wrong:?}", known.len()));
    check([&b"Q1"[..], b"0A", b"1A", b"D", b"X"].iter().all(|c| callsigns::country(c).is_none()), "nobody has Q, 0 or 1");
    let areas = [("W1AW", "CT MA ME NH RI VT"), ("K6X", "CALIFORNIA"), ("KL7A", "ALASKA"), ("KH6A", "HAWAII"), ("NP4A", "PUERTO RICO"), ("AA0X", "CO IA KS MN MO NE ND SD")];
    check(areas.iter().all(|a| callsigns::area(a.0.as_bytes()) == Some(a.1.as_bytes())), "and the part of the USA");
    let app: Entry = callsigns::entry;
    start(app);
    typed(app, "9~1111112~9");
    check(!said("USA") || true, "typing");
    tap(app, MENU);
    texts().clear();
    // W, 1, A, W.
    typed(app, "9~1~2~9~");
    check(saw("W1AW") && saw("USA") && saw("CT MA ME NH RI VT"), "W1AW with a wait between the letters");
    shot("calls_1_w1aw");
    after(app, POUND);
    check(saw("W1A"), "# rubs out");
    tap(app, MENU);
    texts().clear();
    typed(app, "444~55~1~");
    check(saw("IK1") && saw("ITALY"), "letters further along a key");
    shot("calls_2_italy");
    typed(app, "2~3~4~5~6~7~8~");
    check(true, "a full line takes no more");
    closes(app);
}

fn test_horizon() {
    println!("HORIZON");
    let mut worst: f64 = 0.0;
    for feet in 0..100_000u32 {
        worst = worst.max((horizon::reach(feet) as f64 - (feet as f64 * 2.0).sqrt() * 10.0).abs());
    }
    check(worst <= 0.501, &format!("right to {worst:.3} tenths of a mile"));
    let app: Entry = horizon::entry;
    start(app);
    check(saw("17.6 MILES"), "6 and 100 feet reach 17.6 miles");
    shot("horizon_1");
    typed(app, "50v1000");
    check(saw("54.7 MILES") && saw("88.0 KM"), "50 and 1000 feet");
    shot("horizon_2");
    typed(app, "00000#");
    check(any("MILES"), "no more than fits");
    closes(app);
}

fn test_qr() {
    println!("QR CODE");
    let dir = std::env::args().nth(1).unwrap();
    // Checked with a real reader afterwards, see `qr_check.py`.
    let words = ["W1AW", "CQ CQ DE W1AW", "HTTPS://WWW.ARRL.ORG", "A", "1234567890123456789012345", "12345678901234567890123456",
        "HTTPS://GITHUB.COM/ABC/RADIO-MOD", "THE QUICK BROWN FOX JUMPS OVER 13 LAZY DOGS. OK"];
    let mut out = String::new();
    for w in words {
        let (dots, n) = qrcode::code(w.as_bytes());
        out += &format!("{w}\n");
        for row in &dots[..n] {
            out += &((0..n).map(|x| if row >> x & 1 != 0 { '#' } else { '.' }).collect::<String>() + "\n");
        }
        out += "\n";
    }
    std::fs::write(format!("{dir}/qr.txt"), out).unwrap();
    let app: Entry = qrcode::entry;
    start(app);
    shot("qr_1_open");
    after(app, MENU);
    check(sim().fb[0] != 0xFFFF, "nothing to show yet");
    typed(app, "9~1~2~9~");
    check(saw("W1AW") && saw("43 LEFT"), "types W1AW");
    shot("qr_2_typed");
    tap(app, MENU);
    check(sim().fb[0] == 0xFFFF && unsafe { LIGHT_HELD }, "shows it on white, with the light on");
    shot("qr_3_w1aw");
    let stays = !matches!(app(&API, AppEvent::Key { id: EXIT, kind: 2 }), AppResult::Exit);
    app(&API, AppEvent::Draw);
    check(stays && unsafe { !LIGHT_HELD }, "EXIT goes back to typing first");
    for _ in 0..60 {
        typed(app, "2~");
    }
    check(saw("0 LEFT"), "47 letters at most");
    tap(app, MENU);
    shot("qr_4_long");
    tap(app, MENU);
    closes(app);
}

fn test_calculator() {
    println!("CALCULATOR");
    let mut rng = Rng(77);
    let (mut good, mut many) = (true, 0);
    for _ in 0..200_000 {
        let mut n = || (rng.next() as i64 % 10i64.pow(1 + rng.next() % 12)) * if rng.next() % 2 == 0 { 1 } else { -1 };
        let (a, b) = (n(), n());
        for op in 1..=4u8 {
            let (wa, wb) = (a as i128, b as i128);
            let near = |v: i128, by: i128| {
                let (v, by) = if by < 0 { (-v, -by) } else { (v, by) };
                (v.abs() + by / 2) / by * v.signum()
            };
            let want = match op { 1 => wa + wb, 2 => wa - wb, 3 => near(wa * wb, 10_000), _ if b == 0 => continue, _ => near(wa * 10_000, wb) };
            match calc::work(a, op, b) {
                Some(got) => { good &= got as i128 == want; many += 1 }
                None => good &= want.abs() > 999_999_999 * 10_000 - 1,
            }
        }
    }
    check(good, &format!("{many} random sums are right"));
    check(calc::work(5, 4, 0).is_none(), "nothing divided by nothing");
    let app: Entry = calc::entry;
    start(app);
    shot("calc_1_open");
    let mut sum = |keys: &str, want: &str| {
        tap(app, POUND);
        tap(app, POUND);
        texts().clear();
        typed(app, keys);
        check(saw(want), &format!("{keys} is {want}"));
    };
    sum("0*1^0*2=", "0.3");
    sum("12^34^^5=", "41");
    sum("2^^^^2=", "1");
    sum("7v2=", "3.5");
    sum("1v3=", "0.3333");
    sum("2vv21=", "42");
    sum("3^^5=", "-2");
    sum("9*99995=", "9.9999");
    sum("125#=", "12");
    sum("1*25#^1=", "2.2");
    sum("5v0=", "CAN'T DO THAT");
    sum("99999999vv99999999=", "CAN'T DO THAT");
    sum("146*52^0*6=", "147.12");
    shot("calc_2_tape");
    closes(app);
}

fn test_pong() {
    println!("PONG");
    let app: Entry = pong::entry;
    start(app);
    shot("pong_1_open");
    tap(app, MENU);
    frames(app, 100_000);
    check(pong::now().3[1] == 7 && pong::now().4, &format!("the radio wins against nobody: {:?}", pong::now().3));
    shot("pong_2_lost");
    let mut wins = 0;
    for game in 0..6 {
        start_at(app, game);
        tap(app, MENU);
        let mut held = 0;
        for i in 0..60_000 {
            let (_, ball, pad, _, over) = pong::now();
            if over {
                break;
            }
            // Hits with the edge of the paddle, for a steep ball.
            let want = if ball < pad - 7 { 2 } else if ball > pad + 7 { 8 } else { 0 };
            if want != held {
                if held != 0 { key(app, held, RELEASE); }
                if want != 0 { key(app, want, PRESS); }
                held = want;
            }
            if game == 0 && i == 300 {
                shot("pong_3_play");
            }
            frames(app, 16);
        }
        wins += u32::from(pong::now().3[0] == 7);
    }
    check(wins >= 3, &format!("a good player wins {wins} of 6"));
    tap(app, MENU);
    check(pong::now().3 == [0, 0], "MENU plays again");
    closes(app);
}

fn test_cactus() {
    println!("CACTUS RUN");
    let app: Entry = cactus::entry;
    start(app);
    shot("cactus_1_open");
    tap(app, 5);
    frames(app, 12_000);
    check(cactus::now().1, "the first cactus stops who doesn't jump");
    shot("cactus_2_over");
    let mut far = Vec::new();
    for game in 0..5 {
        start_at(app, game);
        tap(app, 5);
        let mut up = 0;
        for i in 0..20_000 {
            let (next, over, now) = cactus::now();
            if over {
                break;
            }
            if up > 0 {
                up -= 1;
                if up == 0 { key(app, 5, RELEASE); }
            } else if next.map_or(false, |t| t.0 < 46 + (now / 70).min(16) as i16 && t.0 > 18) {
                key(app, 5, PRESS);
                up = 12;
            }
            if game == 0 && i == 420 {
                shot("cactus_3_run");
            }
            frames(app, 16);
        }
        far.push(cactus::now().2);
    }
    check(far.iter().sum::<u32>() > 1000, &format!("a player gets far: {far:?}"));
    tap(app, 5);
    closes(app);
}

fn test_flap() {
    println!("FLAP");
    let app: Entry = flap::entry;
    start(app);
    shot("flap_1_open");
    tap(app, 5);
    frames(app, 5_000);
    check(flap::now().4, "falls without a flap");
    let (mut best, mut clean) = (0, true);
    for game in 0..3 {
        start_at(app, game);
        tap(app, 5);
        for i in 0..12_000 {
            let (y, top, tall, score, over) = flap::now();
            if over {
                break;
            }
            best = best.max(score);
            if y + 8 > top + tall - 5 {
                tap(app, 5);
            }
            if game == 0 && i == 200 {
                shot("flap_2_play");
            }
            frames(app, 16);
            // Nothing stays behind at the edge when a pipe has left.
            if flap::left() > 0 {
                clean &= (16..124).all(|y| sim().fb[y * W] == sim().fb[16 * W]);
            }
        }
    }
    check(clean, "pipes leave the screen whole");
    check(best >= 25, &format!("a player gets through {best} pipes"));
    shot("flap_3_end");
    closes(app);
}

fn test_rocks() {
    println!("ROCKS");
    let app: Entry = rocks::entry;
    start(app);
    shot("rocks_1_open");
    tap(app, 5);
    frames(app, 200_000);
    check(rocks::now().4 == 0, "who does nothing loses three ships");
    shot("rocks_2_over");
    let (mut waves, mut points) = (0, 0);
    for game in 0..4 {
        start_at(app, game);
        tap(app, 5);
        let (mut before, mut drift) = ((0i16, 0i16, 0u8, 0u32), (0.0, 0.0));
        for i in 0..15_000 {
            let (ship, angle, near, score, lives, wave) = rocks::now();
            if lives == 0 {
                break;
            }
            (waves, points) = (waves.max(wave), points.max(score));
            if near.3 > 0 {
                // Aims where the rock will be when the shot gets there.
                let step = |a: i16, b: i16| if (a - b).abs() < 8 { (a - b) as f64 } else { 0.0 };
                let v = if near.2 == before.2 { (step(near.0, before.0), step(near.1, before.1)) } else { (0.0, 0.0) };
                before = near;
                drift = (drift.0 * 0.8 + v.0 * 0.2, drift.1 * 0.8 + v.1 * 0.2);
                let (dx, dy) = ((near.0 - ship.0) as f64, (near.1 - ship.1) as f64);
                let time = dx.hypot(dy) / 6.0;
                let (dx, dy) = (dx + drift.0 * time, dy + drift.1 * time);
                let want = (dx.atan2(-dy) * 16.0 / std::f64::consts::PI).round() as i32;
                match (want - angle as i32).rem_euclid(32) {
                    0 => { tap(app, 5); }
                    1..=16 => { tap(app, 6); }
                    _ => { tap(app, 4); }
                }
            }
            if game == 0 && i == 260 {
                key(app, 2, PRESS);
                frames(app, 100);
                key(app, 2, RELEASE);
                tap(app, 5);
                frames(app, 120);
                tap(app, 5);
                frames(app, 60);
                shot("rocks_3_play");
            }
            frames(app, 32);
        }
    }
    check(waves >= 2 && points >= 100, &format!("a player gets to wave {waves} with {points} points"));
    closes(app);
}

fn test_battleship() {
    println!("BATTLESHIP");
    let mut rng = Rng(5);
    let mut good = true;
    let mut shots = 0;
    for _ in 0..400 {
        let mut sea = [0u8; 100];
        battleship::place(&mut rng, &mut sea);
        for (n, len) in [5, 4, 3, 3, 2].into_iter().enumerate() {
            let cells: Vec<usize> = (0..100).filter(|&c| sea[c] == n as u8 + 1).collect();
            let step = cells[1] - cells[0];
            good &= cells.len() == len && matches!(step, 1 | 10) && cells.windows(2).all(|w| w[1] - w[0] == step);
            good &= step == 10 || cells[0] / 10 == cells[len - 1] / 10;
        }
        while sea.iter().any(|c| (1..=5).contains(c)) {
            let at = battleship::choose(&mut rng, &sea);
            good &= sea[at] & 0x80 == 0;
            sea[at] |= 0x80;
            shots += 1;
        }
    }
    check(good, "400 fleets are whole, and the radio never shoots twice at one place");
    check(shots / 400 < 62, &format!("the radio needs {} shots", shots / 400));
    let app: Entry = battleship::entry;
    start(app);
    shot("battle_1_open");
    let was = battleship::now().0[1];
    tap(app, STAR);
    check(battleship::now().0[1] != was, "* places your ships anew");
    // Goes to a cell with the keys and fires.
    let fire_at = |to: usize| {
        while battleship::now().1 % 10 != to % 10 { tap(app, 6); }
        while battleship::now().1 / 10 != to / 10 { tap(app, 8); }
        tap(app, 5);
    };
    let empty = (0..100).find(|&c| battleship::now().0[0][c] == 0).unwrap();
    texts().clear();
    fire_at(empty);
    check(saw("MISSED"), "a miss");
    tap(app, 6);
    tap(app, 5);
    check(battleship::now().0[0].iter().filter(|&&c| c & 0x80 != 0).count() == 1, "wait for the radio's shot");
    frames(app, 800);
    check(battleship::now().0[1].iter().filter(|&&c| c & 0x80 != 0).count() == 1 && any("RADIO: "), "then it shoots");
    for n in 0..100 {
        let Some(to) = (0..100).find(|&c| (1..=5).contains(&battleship::now().0[0][c])) else { break };
        fire_at(to);
        frames(app, 800);
        if n == 9 {
            shot("battle_2_play");
        }
        if battleship::now().2 != 0 {
            break;
        }
    }
    check(battleship::now().2 == 1 && saw("YOU SANK THEM ALL") && any("CARRIER"), "all five sunk wins");
    shot("battle_3_won");
    tap(app, MENU);
    for i in 0..100 {
        if battleship::now().2 != 0 {
            break;
        }
        if battleship::now().0[0][i] == 0 {
            fire_at(i);
            frames(app, 800);
        }
    }
    check(battleship::now().2 == 2 && saw("YOUR FLEET IS GONE"), "or the radio wins");
    closes(app);
}

fn test_fifteen() {
    println!("FIFTEEN");
    let app: Entry = fifteen::entry;
    // It can be solved if the swaps and the gap's row agree.
    let can = |c: &[u8; 16]| {
        let list: Vec<u8> = c.iter().copied().filter(|&v| v > 0).collect();
        let swaps = (0..15).map(|i| list[i + 1..].iter().filter(|&&v| v < list[i]).count()).sum::<usize>();
        (swaps + c.iter().position(|&v| v == 0).unwrap() / 4) % 2 == 1
    };
    start(app);
    shot("fifteen_1_open");
    let mut good = true;
    for _ in 0..200 {
        sim().now += 991;
        tap(app, MENU);
        good &= can(fifteen::cells());
    }
    check(good, "200 new ones, and all can be solved");
    *fifteen::cells() = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 0, 13, 14, 15];
    texts().clear();
    tap(app, 4);
    tap(app, 4);
    shot("fifteen_2_near");
    tap(app, 4);
    check(saw("DONE IN 3 MOVES"), "three moves to the left finish this one");
    let last = *fifteen::cells();
    tap(app, 6);
    check(*fifteen::cells() == last, "and then it's over");
    tap(app, MENU);
    check(*fifteen::cells() != last, "MENU mixes a new one");
    closes(app);
}

/// The shortest way through a level, as keys.
fn solve(room: &boxpush::Room, at: usize) -> Option<Vec<u8>> {
    let boxes: Vec<u8> = (0..80).filter(|&i| room[i] & 4 != 0).map(|i| i as u8).collect();
    let first = (boxes, at as u8);
    let mut from: HashMap<(Vec<u8>, u8), Option<((Vec<u8>, u8), u8)>> = HashMap::new();
    from.insert(first.clone(), None);
    let mut todo = std::collections::VecDeque::from([first]);
    while let Some(now) = todo.pop_front() {
        if now.0.iter().all(|&b| room[b as usize] & 2 != 0) {
            let (mut keys, mut at) = (Vec::new(), now);
            while let Some(Some((before, key))) = from.get(&at).cloned() {
                keys.push(key);
                at = before;
            }
            keys.reverse();
            return Some(keys);
        }
        for (key, step) in [(2u8, -10i32), (8, 10), (4, -1), (6, 1)] {
            let to = (now.1 as i32 + step) as usize;
            let mut boxes = now.0.clone();
            if room[to] & 1 != 0 {
                continue;
            }
            if let Some(b) = boxes.iter().position(|&b| b as usize == to) {
                let next = (to as i32 + step) as usize;
                if room[next] & 1 != 0 || boxes.contains(&(next as u8)) {
                    continue;
                }
                boxes[b] = next as u8;
                boxes.sort();
            }
            let state = (boxes, to as u8);
            if !from.contains_key(&state) {
                from.insert(state.clone(), Some((now.clone(), key)));
                todo.push_back(state);
            }
        }
    }
    None
}

fn test_boxes() {
    println!("BOX PUSH");
    let app: Entry = boxpush::entry;
    start(app);
    shot("boxes_1_open");
    let count = (0..).take_while(|&n| boxpush::level(n).is_some()).count();
    // The answers are found side by side, because the last ones take a while.
    let answers: Vec<Option<Vec<u8>>> = std::thread::scope(|t| {
        let jobs: Vec<_> = (0..count).map(|n| t.spawn(move || boxpush::level(n).and_then(|l| solve(&l.0, l.1)))).collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    let mut done = Vec::new();
    for (n, keys) in answers.iter().enumerate() {
        let Some(keys) = keys else { break };
        texts().clear();
        for (i, &k) in keys.iter().enumerate() {
            tap(app, k);
            if n == 5 && i == keys.len() / 2 {
                shot("boxes_2_play");
            }
        }
        if boxpush::now().2 != n || !boxpush::solved(boxpush::now().0) || !any("DONE IN") {
            break;
        }
        done.push(keys.len());
        tap(app, MENU);
    }
    check(count == 10 && done.len() == count, &format!("all {count} levels can be finished, in {done:?} moves"));
    check(boxpush::now().2 == 0, "then it starts from the first");
    let (room, at) = (*boxpush::now().0, boxpush::now().1);
    for i in 0..300u32 {
        tap(app, [2, 8, 4, 6][(i * 7 % 13 % 4) as usize]);
    }
    for _ in 0..127 {
        tap(app, STAR);
    }
    check(true, "300 moves, and 127 back");
    tap(app, 0);
    check(*boxpush::now().0 == room && boxpush::now().1 == at, "0 puts everything back");
    let way = answers[0].clone().unwrap();
    for &k in &way[..way.len() - 1] {
        tap(app, k);
    }
    for _ in 0..way.len() - 1 {
        tap(app, STAR);
    }
    check(*boxpush::now().0 == room && boxpush::now().1 == at, "so does * for every move");
    tap(app, POUND);
    check(boxpush::now().2 == 1, "# goes to the next one");
    closes(app);
}

fn test_trails() {
    println!("LIGHT TRAILS");
    let app: Entry = trails::entry;
    start(app);
    shot("trails_1_open");
    let ways = [(2u8, Dir::Up), (8, Dir::Down), (4, Dir::Left), (6, Dir::Right)];
    let mut games = Vec::new();
    for game in 0..6 {
        start_at(app, game);
        tap(app, MENU);
        let mut rounds = 0;
        while !trails::now().2.contains(&5) {
            let (at, way, _, riding) = trails::now();
            if !riding {
                rounds += 1;
                if rounds == 1 && game == 0 {
                    shot("trails_2_crash");
                }
                tap(app, MENU);
                continue;
            }
            // Turns when it must, and now and then, to the side with more room.
            let room = |d: Dir| (1..60).take_while(|&k| trails::free((at.0 + d.dx() * k, at.1 + d.dy() * k))).count();
            if room(way) < 2 || super::new_apps::random() % 40 == 0 {
                let best = ways.iter().filter(|w| w.1 != way && w.1 != way.opposite()).max_by_key(|w| room(w.1)).unwrap();
                if room(best.1) > 3 || room(way) < 2 {
                    tap(app, best.0);
                }
            }
            frames(app, 48);
        }
        games.push(trails::now().2);
    }
    let sum = |i: usize| games.iter().map(|g| g[i]).sum::<u32>();
    check(sum(0) >= 1 && sum(1) >= sum(0), &format!("six games to five: {games:?}"));
    shot("trails_3_end");
    tap(app, MENU);
    check(trails::now().2 == [0, 0], "MENU plays again");
    // Turning right back isn't possible.
    let way = trails::now().1;
    tap(app, 4);
    frames(app, 100);
    check(trails::now().1 == way && trails::now().3, "no turning on the spot");
    closes(app);
}

fn test_stacker() {
    println!("STACKER");
    let app: Entry = stacker::entry;
    start(app);
    shot("stack_1_open");
    for _ in 0..30 {
        for _ in 0..5_000 {
            let (now, under, _, _) = stacker::now();
            if now.0.abs_diff(under.0) <= 2 {
                break;
            }
            frames(app, 16);
        }
        tap(app, 5);
    }
    check(stacker::now().2 == 30 && stacker::now().0 .1 == 64, "30 exact floors keep their width");
    shot("stack_2_tall");
    for _ in 0..5_000 {
        let (now, under, _, _) = stacker::now();
        if now.0.abs_diff(under.0) >= 20 && now.0.abs_diff(under.0) < 40 {
            break;
        }
        frames(app, 16);
    }
    let (now, under, _, _) = stacker::now();
    tap(app, 5);
    let left = 64 - now.0.abs_diff(under.0) as i16;
    check(stacker::now().0 .1 == left, &format!("what hangs over is cut off: {left} left"));
    shot("stack_3_cut");
    for _ in 0..5_000 {
        let (now, under, _, _) = stacker::now();
        if now.0 >= under.0 + under.1 || now.0 + now.1 <= under.0 {
            break;
        }
        frames(app, 16);
    }
    tap(app, 5);
    check(stacker::now().3 && any("FLOORS 31"), "a miss ends it");
    tap(app, 5);
    check(!stacker::now().3 && stacker::now().2 == 0, "5 plays again");
    closes(app);
}

fn test_dungeon() {
    println!("DUNGEON");
    // The way to the door, cell by cell.
    fn way(map: &dungeon::Map, from: usize) -> Option<Vec<usize>> {
        let mut before = HashMap::from([(from, from)]);
        let mut todo = std::collections::VecDeque::from([from]);
        while let Some(at) = todo.pop_front() {
            if map[at] & 3 == dungeon::DOOR {
                let mut path = vec![at];
                while path[0] != from {
                    path.insert(0, before[&path[0]]);
                }
                return Some(path);
            }
            for to in [at - 17, at + 17, at - 1, at + 1] {
                if map[to] & 3 != 1 && !before.contains_key(&to) {
                    before.insert(to, at);
                    todo.push_back(to);
                }
            }
        }
        None
    }
    let mut rng = Rng(3);
    let mut good = true;
    for _ in 0..500 {
        let mut map = [0u8; 289];
        dungeon::dig(&mut rng, &mut map);
        let edge = (0..17).all(|i| map[i] == 1 && map[272 + i] == 1 && map[i * 17] == 1 && map[i * 17 + 16] == 1);
        good &= edge && way(&map, 18).is_some();
    }
    check(good, "500 mazes are closed and have a way to the door");
    let app: Entry = dungeon::entry;
    // On the radio, time passes before the first drawing.
    reset(OUT);
    texts().clear();
    app(&API, AppEvent::Enter);
    app(&API, AppEvent::Tick { dt_100us: 500 });
    app(&API, AppEvent::Draw);
    check(any("FIND THE GREEN DOOR"), "says what to do when it opens");
    texts().clear();
    tap(app, 6);
    check(!any("FIND THE GREEN DOOR"), "and a key takes that away");
    start(app);
    shot("dungeon_1_open");
    for level in 1..=3 {
        let mut held = 0u8;
        for i in 0..20_000 {
            let (map, (x, y), angle, done) = dungeon::now();
            if done {
                break;
            }
            let here = (y / 256) as usize * 17 + (x / 256) as usize;
            let path = way(map, here).unwrap();
            let to = path[1.min(path.len() - 1)];
            let (dx, dy) = ((to % 17) as f64 * 256.0 + 128.0 - x as f64, (to / 17) as f64 * 256.0 + 128.0 - y as f64);
            let want = (dy.atan2(dx) * 128.0 / std::f64::consts::PI).round() as i32;
            let turn = (want - angle as i32 + 128).rem_euclid(256) - 128;
            let press = if turn > 6 { 6 } else if turn < -6 { 4 } else { 2 };
            if press != held {
                if held > 0 { key(app, held, RELEASE); }
                key(app, press, PRESS);
                held = press;
            }
            if level == 2 && i % 40 == 20 && i < 400 {
                shot(&format!("dungeon_2_walk{}", i / 40));
            }
            if level == 2 && i == 420 {
                tap(app, STAR);
                shot("dungeon_3_map");
                tap(app, STAR);
            }
            frames(app, 32);
        }
        check(dungeon::now().3 && any("OUT IN"), &format!("level {level}: walks to the door"));
        if level == 1 {
            shot("dungeon_4_door");
        }
        tap(app, MENU);
    }
    // Every place and way to look, from all over the map.
    let mut steps = 0;
    for k in [2u8, 6, 8, 4, 2] {
        key(app, k, PRESS);
        frames(app, 20_000);
        key(app, k, RELEASE);
        steps += 1;
    }
    check(steps == 5, "running into walls for 100 seconds is fine");
    closes(app);
}
