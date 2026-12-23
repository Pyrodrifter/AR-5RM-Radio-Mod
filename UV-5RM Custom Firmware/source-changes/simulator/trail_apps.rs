//! Tests for the TRAIL KIT folder.

use super::folder_apps::{after, closes, start};
use super::new_apps::{frames, saw, tap};
use super::*;

const PRESS: u8 = 0;
const LONG: u8 = 3;
const STAR: u8 = 10;
const POUND: u8 = 11;
const MENU: u8 = 12;
const EXIT: u8 = 13;
const UP: u8 = 14;
const DOWN: u8 = 15;

pub fn test() {
    test_check_in();
    test_pace();
    test_cross_fix();
    test_storm();
    test_search_plan();
    test_feels_like();
    test_air_signals();
    test_sea_flags();
    test_cpr();
    test_big_sign();
}

fn key(app: Entry, id: u8, kind: u8) {
    app(&API, AppEvent::Key { id, kind });
    app(&API, AppEvent::Draw);
}

fn type_in(app: Entry, digits: &str) {
    for c in digits.chars() {
        tap(app, match c { '*' => STAR, '#' => POUND, 'v' => DOWN, '^' => UP, c => c as u8 - b'0' });
    }
}

/// Lets minutes go by without a frame for each.
fn later(app: Entry, secs: u32) {
    texts().clear();
    sim().now = sim().now.wrapping_add(secs * 10_000);
    frames(app, 32);
}

/// Titles are drawn letter by letter.
fn any(part: &str) -> bool {
    super::folder_apps::any(part) || texts().concat().contains(part)
}

fn held() -> bool {
    unsafe { LIGHT_HELD }
}

fn color_at(x: usize, y: usize) -> u16 {
    sim().fb[y * W + x]
}

fn test_check_in() {
    println!("CHECK IN");
    let app: Entry = checkin::entry;
    start(app);
    shot("checkin_1_open");
    check(any("PRESS A TEAM'S NUMBER") && any("30 MIN"), "says how it works");
    tap(app, 1);
    later(app, 60);
    check(any("1:00"), "a minute since team 1 called");
    tap(app, 2);
    later(app, 24 * 60);
    tap(app, 5);
    later(app, 65);
    check(any("26:05") && any("25:05") && any("1:05") && !held(), "each team has its own clock");
    shot("checkin_2_out");
    later(app, 300);
    check(held() && any("31:05"), "a late team keeps the light on");
    shot("checkin_3_late");
    tap(app, 1);
    check(!any("31:05 ") && { later(app, 1); any("0:01") }, "it called");
    tap(app, STAR);
    later(app, 1);
    check(any("31:07"), "* takes that back");
    tap(app, 1);
    later(app, 3600);
    check(any("1:00:00"), "an hour");
    let stays = matches!(app(&API, AppEvent::Key { id: EXIT, kind: 2 }), AppResult::Continue);
    app(&API, AppEvent::Draw);
    check(stays && any("STILL OUT"), "EXIT asks first when teams are out");
    shot("checkin_4_exit");
    tap(app, MENU);
    check(any("60 MIN"), "MENU changes the limit");
    let stays = matches!(app(&API, AppEvent::Key { id: EXIT, kind: 2 }), AppResult::Continue);
    check(stays, "and another key takes the question away");
    for i in 1..=9 {
        key(app, i, LONG);
    }
    check(any("PRESS A TEAM'S NUMBER") && !held(), "holding the number brings a team back");
    // The radio's clock starts again after five days.
    sim().now = u32::MAX - 50_000;
    tap(app, 9);
    later(app, 10);
    check(any("0:10"), "goes on when the radio's clock starts over");
    key(app, 9, LONG);
    closes(app);
}

fn test_pace() {
    println!("PACE COUNT");
    let app: Entry = pace::entry;
    start(app);
    shot("pace_1_open");
    for _ in 0..65 {
        tap(app, 5);
    }
    check(saw("100 M") && saw("65 PACES") && saw("0.06 MILES"), "65 paces are 100 meters");
    for _ in 0..24 {
        tap(app, UP);
    }
    check(saw("2500 M") && saw("1.55 MILES"), "the up arrow is 100 more");
    shot("pace_2_beads");
    after(app, DOWN);
    check(any("2498 M") && any("1624 PACES"), "down takes a pace back");
    tap(app, MENU);
    shot("pace_3_set");
    type_in(app, "50");
    tap(app, MENU);
    check(saw("3248 M"), "another length of step");
    tap(app, MENU);
    type_in(app, "3");
    after(app, MENU);
    check(any("2498 M"), "a number that can't be goes back to 65");
    key(app, 0, LONG);
    check(saw("0 M"), "holding 0 starts again");
    closes(app);
}

fn test_cross_fix() {
    println!("CROSS FIX");
    let app: Entry = crossfix::entry;
    let (mut worst, mut fixes, mut wrong) = (0.0f64, 0, 0);
    for _ in 0..200_000 {
        let r = |n: u32| super::new_apps::random() % n;
        let v = [1 + r(500), r(361), r(361), r(361)];
        let [d, way, a, b] = v.map(|x| x as f64);
        // Two lines, solved as two equations.
        let unit = |t: f64| (t.to_radians().sin(), t.to_radians().cos());
        let ((ax, ay), (bx, by), (wx, wy)) = (unit(a), unit(b), unit(way));
        let (px, py) = (d * wx, d * wy);
        let det = -ax * by + ay * bx;
        let (ta, tb) = ((-px * by + py * bx) / det, (ax * py - ay * px) / det);
        match crossfix::fix(&v) {
            crossfix::Fix::At(fa, fb, good) => {
                fixes += 1;
                let miss = |x: f64, y: u32| (x - y as f64).abs() / (1.0 + x.abs() * 0.01);
                worst = worst.max(miss(ta, fa)).max(miss(tb, fb));
                wrong += (good != (det.abs() >= 0.5) && (det.abs() - 0.5).abs() > 1e-4) as u32;
            }
            crossfix::Fix::Never => wrong += (det.abs() > 0.031 && ta > 0.01 && tb > 0.01) as u32,
        }
    }
    check(worst < 1.0 && wrong == 0 && fixes > 20_000, &format!("{fixes} crossings are within 1% ({worst:.2}, {wrong} wrong)"));
    start(app);
    shot("cross_1_open");
    check(any("0.7") && any("GOOD ANGLE"), "a square corner: both are 0.7 away");
    type_in(app, "25v90v20v340");
    check(any("3.7"), "2.5 miles apart, bearings 20 and 340");
    shot("cross_2_map");
    texts().clear();
    type_in(app, "vvvv45");
    check(any("DON'T"), "lines that part");
    shot("cross_3_never");
    for w in [0u32, 1, 45, 89, 90, 180, 270, 359] {
        for a in (0..360).step_by(7) {
            for b in (0..360).step_by(11) {
                let _ = crossfix::fix(&[9999, w, a, b]);
            }
        }
    }
    closes(app);
}

fn test_storm() {
    println!("STORM");
    let app: Entry = storm::entry;
    start(app);
    shot("storm_1_open");
    let strike = |secs: u32| {
        key(app, 5, PRESS);
        sim().now += secs * 10_000;
        frames(app, 16);
        texts().clear();
        key(app, 5, PRESS);
    };
    strike(50);
    check(any("10.0 MILES") && any("16.7 KM") && any("STAY CLOSE"), "50 seconds are ten miles");
    strike(35);
    check(any("7.0 MILES") && any("COMING CLOSER"), "the next is nearer");
    strike(12);
    check(any("2.4 MILES") && any("TAKE SHELTER NOW") && any("30:00"), "under 30 seconds: shelter");
    later(app, 65);
    check(any("28:55"), "counts 30 minutes from the thunder");
    strike(12);
    check(any("ABOUT AS FAR"), "as far as before");
    strike(24);
    check(any("MOVING AWAY"), "farther");
    for i in 0..9 {
        strike(8 + i * 5);
    }
    shot("storm_2_log");
    key(app, 5, PRESS);
    shot("storm_3_listen");
    check(any("LISTEN"), "waits for the thunder");
    tap(app, STAR);
    check(any("9.6 MILES"), "* if there was none");
    key(app, 5, PRESS);
    later(app, 91);
    frames(app, 32);
    check(any("9.6 MILES") && !held(), "nobody hears it after 90 seconds");
    later(app, 1800);
    check(any("30 MIN WITHOUT"), "says when 30 minutes are over");
    after(app, MENU);
    check(any("5 WHEN YOU SEE A FLASH"), "MENU clears it");
    closes(app);
}

fn test_search_plan() {
    println!("SEARCH PLAN");
    let app: Entry = searchplan::entry;
    let mut bad = 0;
    for _ in 0..200_000 {
        let r = |n: u32| super::new_apps::random() % n;
        let v = [r(100), r(241), r(51), r(1000), r(10_000)];
        let [n, h, s, w, a] = v.map(|x| x as f64);
        let feet = n * h / 10.0 * s / 10.0 * 5280.0;
        match searchplan::plan(&v) {
            None => bad += (feet > 0.0 && a > 0.0) as u32,
            Some((cover, chance, apart)) => {
                let c = (feet * w / (a * 43560.0)).min(20.0);
                bad += ((c * 1000.0 - cover as f64).abs() > 1.01) as u32;
                bad += ((1.0 - (-c).exp()) * 100.0 - chance as f64 > 0.7 || chance as f64 - (1.0 - (-c).exp()) * 100.0 > 0.7) as u32;
                bad += ((a * 43560.0 / feet - apart as f64).abs() > 0.51) as u32;
            }
        }
    }
    check(bad == 0, &format!("200,000 plans agree with the formula ({bad} don't)"));
    start(app);
    shot("search_1_open");
    // 12 miles of track, 60 feet wide, on 80 acres: 1.09.
    check(any("66%") && any("1.1") && any("55 FT"), "six people for two hours on 80 acres");
    type_in(app, "3");
    check(any("42%"), "with three");
    type_in(app, "vvvv0");
    check(any("NO TIME, SPEED OR AREA"), "no area");
    closes(app);
}

fn test_feels_like() {
    println!("FEELS LIKE");
    use feels::Feel;
    // From the charts of the weather service.
    let chart = [(40, 5, 36), (30, 15, 19), (0, 15, -19), (-10, 30, -39), (-45, 60, -98), (20, 25, 3)];
    check(chart.iter().all(|&(t, w, v)| feels::feel(t, w, 50) == Feel::Chill(v)), "the wind chill chart");
    let mut bad = Vec::new();
    for t in -60..=130i32 {
        for w in 0..=110u32 {
            let want = 35.74 + 0.6215 * t as f64 + (0.4275 * t as f64 - 35.75) * (w as f64).powf(0.16);
            match feels::feel(t, w, 40) {
                Feel::Chill(v) if t <= 50 && w > 3 => if (want - v as f64).abs() > 0.6 { bad.push((t, w)) },
                Feel::Chill(_) => bad.push((t, w)),
                _ => if t <= 50 && w > 3 { bad.push((t, w)) },
            }
        }
    }
    check(bad.is_empty(), &format!("and the formula, everywhere {:?}", &bad[..bad.len().min(5)]));
    for t in 60..=130i32 {
        for h in 0..=100u32 {
            let (t0, r) = (t as f64, h as f64);
            let easy = (0.5 * (t0 + 61.0 + (t0 - 68.0) * 1.2 + r * 0.094) + t0) / 2.0;
            let mut want = -42.379 + 2.04901523 * t0 + 10.14333127 * r - 0.22475541 * t0 * r - 0.00683783 * t0 * t0
                - 0.05481717 * r * r + 0.00122874 * t0 * t0 * r + 0.00085282 * t0 * r * r - 0.00000199 * t0 * t0 * r * r;
            if h < 13 && (80..=112).contains(&t) {
                want -= (13.0 - r) / 4.0 * ((17.0 - (t0 - 95.0).abs()) / 17.0).max(0.0).sqrt();
            }
            if h > 85 && (80..=87).contains(&t) {
                want += (r - 85.0) / 10.0 * ((87.0 - t0) / 5.0);
            }
            match feels::feel(t, 0, h) {
                Feel::Heat(v) => if easy < 79.99 || (want - v as f64).abs() > 0.6 { bad.push((t, h)) },
                Feel::Air => if easy > 80.01 { bad.push((t, h)) },
                _ => bad.push((t, h)),
            }
        }
    }
    check(bad.is_empty(), &format!("the heat index formula, everywhere {:?}", &bad[..bad.len().min(5)]));
    let app: Entry = feels::entry;
    start(app);
    shot("feels_1_open");
    check(any("19 F") && any("-7 C") && any("COVER"), "30 degrees and 15 miles an hour");
    type_in(app, "0");
    check(any("-19 F") && any("-28 C") && any("SKIN CAN FREEZE"), "0 degrees: skin can freeze");
    shot("feels_2_cold");
    type_in(app, "^v10*");
    check(any("-10") && any("-32 F"), "* is minus");
    texts().clear();
    type_in(app, "*^v96vv60");
    check(any("116 F") && any("DANGER"), "96 degrees and 60 percent");
    shot("feels_3_hot");
    for t in ["130", "0", "60"] {
        type_in(app, "vv");
        type_in(app, t);
        for h in ["100", "0"] {
            type_in(app, "vv");
            type_in(app, h);
            type_in(app, "v");
            texts().clear();
            type_in(app, "*");
            type_in(app, "*");
        }
    }
    closes(app);
}

fn test_air_signals() {
    println!("AIR SIGNALS");
    let app: Entry = airsignals::entry;
    start(app);
    check(any("WE NEED HELP") && any("1/12") && any("IF YOU NEED RESCUE"), "V first");
    let mut seen = Vec::new();
    for i in 0..12 {
        shot(&format!("air_{:02}", i + 1));
        seen.push(texts().concat());
        after(app, DOWN);
    }
    check(any("1/12"), "twelve, and round again");
    check(seen[4].contains("GOING THIS WAY") && seen[5].contains("FOR RESCUE TEAMS"), "five for survivors, then the teams'");
    after(app, MENU);
    check(any("OPERATION COMPLETED"), "MENU goes to the teams'");
    after(app, UP);
    check(any("5/12"), "and back");
    check(airsignals::SIGNS.iter().all(|s| s.0.iter().all(|&(a, b, c, d)| a.max(c) <= 40 && b.max(d) <= 20)), "all inside the field");
    closes(app);
}

fn test_sea_flags() {
    println!("SEA FLAGS");
    let app: Entry = seaflags::entry;
    start(app);
    for i in 0..26 {
        shot(&format!("flag_{}", (b'A' + i) as char));
        let words = texts().concat().replace(' ', "");
        let (name, says) = seaflags::FLAGS[i as usize];
        let has = |b: &[u8]| words.contains(&String::from_utf8_lossy(b).replace(' ', ""));
        if !has(name) || !has(says) || says.len() > 75 {
            check(false, &format!("flag {} has its words", i));
        }
        after(app, DOWN);
    }
    check(any("ALFA"), "26, and round again");
    // The share of each color, against how the flags are described.
    let share = |f: usize, c: u8| (0..3600).filter(|i| seaflags::dot(f, i % 60, i / 60) == c).count() as i32;
    let half = |f, a, b| (share(f, a) - 1800).abs() < 70 && (share(f, b) - 1800).abs() < 70;
    let at = |c: u8| (c - b'A') as usize;
    let halves = [(b'E', b'B', b'R'), (b'G', b'Y', b'B'), (b'H', b'W', b'R'), (b'K', b'Y', b'B'), (b'L', b'Y', b'K'), (b'N', b'B', b'W'),
        (b'O', b'Y', b'R'), (b'U', b'R', b'W'), (b'Y', b'Y', b'R'), (b'D', b'B', b'Y'), (b'F', b'R', b'W')];
    check(halves.iter().all(|&(f, a, b)| half(at(f), a, b)), "eleven flags are half and half");
    let z = [b'Y', b'K', b'R', b'B'].map(|c| share(25, c));
    check(z.iter().all(|&n| (n - 900).abs() < 40), &format!("Z is four quarters {z:?}"));
    let c = |f: u8, x, y| seaflags::dot(at(f), x, y);
    check(c(b'Z', 30, 5) == b'Y' && c(b'Z', 5, 30) == b'K' && c(b'Z', 55, 30) == b'B' && c(b'Z', 30, 55) == b'R', "Z's colors are where they belong");
    check(c(b'O', 5, 50) == b'Y' && c(b'O', 50, 5) == b'R' && c(b'N', 0, 0) == b'B' && c(b'L', 0, 0) == b'Y' && c(b'U', 0, 0) == b'R' && c(b'Y', 0, 0) == b'Y', "and in O, N, L, U and Y");
    let mut names = String::new();
    for k in 2..=9 {
        for _ in 0..if k == 7 || k == 9 { 4 } else { 3 } {
            after(app, k);
            names.push(texts().iter().filter(|t| t.trim().len() == 1).last().unwrap().trim().chars().next().unwrap());
        }
    }
    check(names == "ABCDEFGHIJKLMNOPQRSTUVWXYZ" || names == "BCADEFGHIJKLMNOPQRSTUVWXYZ", &format!("the number keys find every letter: {names}"));
    closes(app);
}

fn test_cpr() {
    println!("CPR PACE");
    let app: Entry = cpr::entry;
    start(app);
    shot("cpr_1_open");
    check(any("CALL FOR HELP FIRST") && any("110/MIN") && held(), "first things first");
    tap(app, 5);
    let from = sim().now;
    let mut beats = 0;
    let (mut before, mut lit) = (cpr::now().0, 0);
    // One round: 30 pushes and the breaths.
    let mut round = 0;
    while !cpr::now().1 && round < 3000 {
        frames(app, 16);
        lit += (color_at(10, 20) != color_at(10, 20 + 60 + 1) && color_at(10, 20) == color_at(150, 70)) as u32;
        if cpr::now().0 != before {
            beats += 1;
            before = cpr::now().0;
            if beats == 16 { shot("cpr_2_push"); }
        }
        round += 1;
    }
    let secs = sim().now.wrapping_sub(from) as f64 / 10_000.0;
    check(beats == 29 && (secs - 30.0 * 60.0 / 110.0).abs() < 0.3 && lit > 0, &format!("30 pushes in {secs:.1} seconds"));
    shot("cpr_3_breathe");
    check(saw("2 BREATHS"), "then 2 breaths");
    frames(app, 5_100);
    check(!cpr::now().1 && cpr::now().0 == 1, "and on");
    while cpr::now().2 < 121 * 10_000 {
        frames(app, 100);
    }
    texts().clear();
    frames(app, 1_100);
    check(any("CHANGE PLACES NOW"), "someone else after two minutes");
    for _ in 0..5 {
        tap(app, UP);
    }
    check(any("120/MIN"), "never faster than 120");
    for _ in 0..9 {
        tap(app, DOWN);
    }
    check(any("100/MIN"), "or slower than 100");
    tap(app, MENU);
    let mut breaths = false;
    let at = cpr::now().2;
    let mut beats = 0;
    let mut before = cpr::now().0;
    while cpr::now().2 - at < 60 * 10_000 {
        frames(app, 16);
        breaths |= cpr::now().1;
        beats += (cpr::now().0 != before) as u32;
        before = cpr::now().0;
    }
    check(!breaths && (99..=101).contains(&beats), &format!("only pushing: {beats} in a minute"));
    tap(app, 5);
    check(any("CALL FOR HELP FIRST"), "5 stops it");
    closes(app);
}

fn test_big_sign() {
    println!("BIG SIGN");
    let app: Entry = bigsign::entry;
    start(app);
    shot("sign_1_open");
    tap(app, MENU);
    check(held(), "the light stays on");
    frames(app, 1700);
    shot("sign_2_help");
    // However it moves, the screen is as if it was drawn anew.
    let mut same = true;
    for i in 0..400 {
        frames(app, 16 * (1 + super::new_apps::random() % 3));
        if i % 40 == 0 {
            tap(app, UP);
        }
        let moved = sim().fb.clone();
        for _ in 0..4 {
            tap(app, STAR);
        }
        same &= moved == sim().fb;
    }
    check(same, "words run across without leaving anything behind");
    tap(app, STAR);
    tap(app, STAR);
    shot("sign_3_colors");
    tap(app, 5);
    let before = sim().fb.clone();
    frames(app, 1000);
    check(before == sim().fb, "5 holds it");
    check(!tap(app, EXIT) && !held(), "EXIT goes back to the words");
    tap(app, DOWN);
    tap(app, DOWN);
    check(any("OK"), "words that are ready");
    tap(app, MENU);
    shot("sign_4_ok");
    tap(app, MENU);
    type_in(app, "222");
    frames(app, 1100);
    for _ in 0..30 {
        tap(app, 5);
        frames(app, 1100);
    }
    check(any("CJJJJJJJ"), "24 letters of your own");
    shot("sign_5_typed");
    tap(app, POUND);
    tap(app, MENU);
    frames(app, 60_000);
    tap(app, MENU);
    // Every letter once, to look at.
    for (i, word) in ["ABCDEFGHIJKLM", "NOPQRSTUVWXYZ", "0123456789-./:"].into_iter().enumerate() {
        tap(app, STAR);
        for c in word.bytes() {
            for k in 0..10u8 {
                let keys: [&[u8]; 10] = [b"0 ", b"1.-/:", b"ABC2", b"DEF3", b"GHI4", b"JKL5", b"MNO6", b"PQRS7", b"TUV8", b"WXYZ9"];
                if let Some(n) = keys[k as usize].iter().position(|&x| x == c) {
                    for _ in 0..=n { tap(app, k); }
                    frames(app, 1100);
                }
            }
        }
        tap(app, MENU);
        for part in 0..8 {
            frames(app, if part == 0 { 1900 } else { 1650 });
            shot(&format!("sign_font_{i}{part}"));
        }
        tap(app, MENU);
    }
    closes(app);
}
