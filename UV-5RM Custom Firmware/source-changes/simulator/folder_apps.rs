//! Tests for the apps that came with the FIELD KIT folder, and for SCANNER and NOISE CHECK.

use super::new_apps::{frames, open, random, saw, tap};
use super::*;

const PRESS: u8 = 0;
const SINGLE: u8 = 2;
const LONG: u8 = 3;
const STAR: u8 = 10;
const POUND: u8 = 11;
const MENU: u8 = 12;
const EXIT: u8 = 13;
const UP: u8 = 14;
const DOWN: u8 = 15;

pub fn test() {
    test_channels();
    test_scanner();
    test_noise();
    test_grid();
    test_sun_and_moon();
    test_light();
    test_radio_talk();
    test_quiz();
    test_resistor();
    test_counter();
    test_dice();
}

/// EXIT closes the app, and it leaves the radio as it should be. As on the radio, the app
/// then gets a `Leave`.
pub fn closes(app: Entry) {
    let exits = matches!(app(&API, AppEvent::Key { id: EXIT, kind: SINGLE }), AppResult::Exit);
    app(&API, AppEvent::Leave);
    let left = unsafe { (GAIN_FIX, LIGHT_HELD) } == (-1, false) && !sim().holds_rx && !sim().af;
    check(exits && left, "EXIT closes it and leaves the receiver and the backlight as they were");
    check(sim().ptt_calls == 0 && sim().tx_enable_calls == 0, "never enables TX");
}

pub fn start(app: Entry) {
    reset(OUT);
    chip_reset();
    texts().clear();
    open(app);
}

pub fn any(part: &str) -> bool {
    texts().iter().any(|t| t.contains(part))
}

/// The texts drawn by one key press.
pub fn after(app: Entry, id: u8) {
    texts().clear();
    tap(app, id);
}

fn test_channels() {
    println!("SCANNER: its channels");
    reset(OUT);
    // Published frequencies: FCC 80.373 (marine), 95.1763 (FRS and GMRS), 95.2763 (MURS), and the AAR's list.
    let known: [(usize, &str, u32); 20] = [
        (0, "CH 16", 156_800_000), (0, "CH 9", 156_450_000), (0, "CH 13", 156_650_000), (0, "CH 22A", 157_100_000),
        (0, "CH 6", 156_300_000), (0, "CH 1A", 156_050_000), (0, "CH 68", 156_425_000), (0, "CH 72", 156_625_000),
        (0, "CH 88A", 157_425_000), (0, "CH 26", 161_900_000), (0, "CH 63A", 156_175_000),
        (1, "AAR 7", 160_215_000), (1, "AAR 84", 161_370_000), (1, "AAR 97", 161_565_000),
        (3, "CH 1", 462_562_500), (3, "CH 8", 467_562_500), (3, "CH 14", 467_712_500), (3, "CH 15", 462_550_000),
        (3, "CH 22", 462_725_000), (4, "CH 3", 151_940_000),
    ];
    for (service, name, hz) in known {
        let found = (0..scanner::count(service)).map(|i| scanner::channel(&API, service, i)).find(|c| c.1.as_bytes() == name.as_bytes());
        check(found.as_ref().map(|c| c.0) == Some(hz), &format!("{name} is {hz} Hz ({:?})", found.map(|c| c.0)));
    }
    let ranges = [(156_050, 162_025), (160_215, 161_565), (118_000, 137_000), (462_550, 467_713), (151_820, 154_600), (151_000, 470_000)];
    for (service, (low, high)) in ranges.into_iter().enumerate() {
        let all: Vec<u32> = (0..scanner::count(service)).map(|i| scanner::channel(&API, service, i).0).collect();
        let mut once = all.clone();
        once.sort();
        once.dedup();
        let inside = all.iter().all(|hz| (low * 1000..=high * 1000).contains(hz));
        check(inside && once.len() == all.len(), &format!("{} channels, each in its band and there once", all.len()));
    }
}

fn test_scanner() {
    println!("SCANNER: listening");
    let app: Entry = scanner::entry;
    start(app);
    check(!sim().holds_rx && unsafe { GAIN_FIX } == 0, "silent while it hops");
    let before = sim().retunes;
    frames(app, 1000);
    check(sim().retunes - before > 100, &format!("goes through {} channels a second", sim().retunes - before));
    shot("scanner_1_hopping");
    let t0 = sim().now;
    add(157_100_000, 110, -1, move |t| t.wrapping_sub(t0) < 50_000);
    texts().clear();
    frames(app, 1500);
    check(sim().tuned == 157_100_000 && sim().holds_rx && saw("CH 22A") && saw("COAST GUARD"), "stops where someone is talking");
    check(unsafe { GAIN_FIX } == -1 && sim().wide && sim().modulation == 0, "and plays it with the usual gain, in wide FM");
    shot("scanner_2_heard");
    frames(app, 4000);
    check(sim().tuned == 157_100_000, "stays through a short gap");
    frames(app, 3500);
    check(!sim().holds_rx, "goes on when it's over");
    // A signal that never opens the squelch: strong for the hop, gone when it looks again.
    let first = sim().now;
    add(156_450_000, 90, -1, move |t| t.wrapping_sub(first) / 300 % 8 == 0);
    frames(app, 6000);
    add(156_800_000, 120, -1, |_| true);
    frames(app, 3000);
    check(sim().tuned == 156_800_000, "a flicker doesn't keep it from the next one");
    after(app, POUND);
    frames(app, 3000);
    check(!sim().holds_rx && any("1 SKIPPED"), "# skips a channel that's always busy");
    tap(app, STAR);
    frames(app, 3000);
    check(sim().tuned == 156_800_000 && sim().holds_rx, "* brings it back");
    tap(app, 0);
    sim().signals.clear();
    frames(app, 8000);
    check(sim().tuned == 156_800_000 && sim().holds_rx, "0 stays on the channel");
    shot("scanner_3_hold");
    tap(app, DOWN);
    check(sim().tuned == 156_450_000, "DOWN goes to the next channel by hand");
    tap(app, 0);
    frames(app, 100);
    check(!sim().holds_rx, "0 again goes on");
    for (service, (name, _)) in scanner::SERVICES.iter().enumerate().skip(1) {
        after(app, MENU);
        let name = std::str::from_utf8(name).unwrap();
        let (hz, ..) = scanner::channel(&API, service, 3);
        check(texts().iter().any(|t| t == &name[..1]), &format!("MENU goes to {name}"));
        sim().signals.clear();
        add(hz, 115, -1, |_| true);
        frames(app, 2500);
        check(sim().tuned == hz && sim().holds_rx && sim().modulation == u8::from(service == 2), "hears a channel there");
        shot(&format!("scanner_4_{}", name.replace(' ', "_")));
    }
    // Every channel of every service can be shown.
    for service in 0..scanner::SERVICES.len() {
        tap(app, service as u8 + 1);
        for _ in 0..scanner::count(service) {
            tap(app, DOWN);
        }
    }
    closes(app);
}

fn test_noise() {
    println!("NOISE CHECK");
    let app: Entry = noisecheck::entry;
    start(app);
    frames(app, 3000);
    check(!sim().holds_rx && !unsafe { SPEAKER_ON }, "silent");
    // 60 with up to 4 on top; the quieter readings are 60 or 61, half a dB each from -160.
    let shown = |n: std::ops::RangeInclusive<i32>| texts().iter().rev().take(6).all(|t| t.parse().is_ok_and(|v: i32| n.contains(&v)));
    check(shown(-130..=-129), &format!("shows the noise of each band {:?}", &texts()[texts().len() - 6..]));
    shot("noise_1_levels");
    add(146_520_000, 150, -1, |_| true);
    frames(app, 2000);
    check(shown(-130..=-129), "someone talking isn't noise");
    tap(app, MENU);
    sim().floor += 20;
    texts().clear();
    frames(app, 4000);
    check(texts().iter().rev().take(6).all(|t| t == "+10DB" || t == "+9DB"), &format!("shows how much worse it got {:?}", &texts()[texts().len() - 6..]));
    shot("noise_2_change");
    sim().floor -= 40;
    frames(app, 5000);
    check(texts().iter().rev().take(6).all(|t| t == "-10DB" || t == "-9DB"), "and how much better");
    tap(app, MENU);
    check(any("CHANGE") || saw("MENU SHOW THE CHANGE"), "MENU goes back to the levels");
    closes(app);
}

fn test_grid() {
    println!("GRID");
    // The ARRL's station, the Greenwich observatory, the Sydney Opera House, and the corners.
    let places: [(f64, f64, &str); 6] = [
        (41.71478, -72.72726, "FN31PR"), (51.47792, -0.00148, "IO91XL"), (-33.85678, 151.21530, "QF56OD"),
        (-90.0, -180.0, "AA00AA"), (90.0, 180.0, "RR99XX"), (0.0, 0.0, "JJ00AA"),
    ];
    for (lat, lon, name) in places {
        let got = grid::square((lat * 1e5).round() as i32, (lon * 1e5).round() as i32);
        check(got == name.as_bytes(), &format!("{lat}, {lon} is {name} ({})", String::from_utf8_lossy(&got)));
        let (a, b) = grid::middle(&got);
        check((a as f64 - lat).abs() < 0.0211 && (b as f64 - lon).abs() < 0.0421, "and the middle of it is close by");
    }
    // Against the same sums in full precision.
    let (mut far, mut off) = (0f64, 0f64);
    for _ in 0..20_000 {
        let mut place = || ((random() % 17_000) as f64 / 100.0 - 85.0, (random() % 36_000) as f64 / 100.0 - 180.0);
        let (p, q) = (place(), place());
        let (a, b, d) = (p.0.to_radians(), q.0.to_radians(), (q.1 - p.1).to_radians());
        let h = ((b - a) / 2.0).sin().powi(2) + a.cos() * b.cos() * (d / 2.0).sin().powi(2);
        let km = 2.0 * h.sqrt().min(1.0).asin() * 6371.0;
        let way = (d.sin() * b.cos()).atan2(a.cos() * b.sin() - a.sin() * b.cos() * d.cos()).to_degrees().rem_euclid(360.0);
        let got = grid::path((p.0 as f32, p.1 as f32), (q.0 as f32, q.1 as f32));
        far = far.max((got.0 as f64 - km).abs() / (km + 2000.0) * 100.0);
        if (50.0..19_900.0).contains(&km) {
            let turn = (got.1 as f64 - way).rem_euclid(360.0);
            off = off.max(turn.min(360.0 - turn));
        }
    }
    check(far < 0.05 && off < 0.2, &format!("20000 distances and directions, at most {far:.3}% and {off:.3} degrees off"));

    let app: Entry = grid::entry;
    unsafe { POSITION = (4_171_478, -7_272_726) };
    start(app);
    check(saw("YOU") && saw("SAME SQUARE"), "starts at the position in SETTINGS");
    shot("grid_1_open");
    // To IO91XL: letters as on a phone, digits as they are.
    for keys in [&[4u8, 4, 4, MENU][..], &[6, MENU], &[9, 1], &[9, 9, MENU], &[5, 5, 5, MENU]] {
        for &k in keys {
            tap(app, k);
        }
    }
    shot("grid_2_far");
    check(["5423 KM", "5424 KM", "5425 KM"].iter().any(|k| saw(k)), &format!("to Greenwich {:?}", texts().iter().filter(|t| t.ends_with(" KM")).last()));
    check(any("52 DEG NE") || any("51 DEG NE") || any("53 DEG NE"), &format!("and northeast {:?}", texts().iter().filter(|t| t.contains("DEG")).last()));
    tap(app, UP);
    texts().clear();
    tap(app, UP);
    check(!saw("YOU"), "typing over the first square makes it another place");
    for _ in 0..3000 {
        tap(app, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, STAR, POUND, MENU, UP, DOWN][random() as usize % 15]);
    }
    check(true, "3000 random keys");
    closes(app);
    unsafe { POSITION = (i32::MAX, i32::MAX) };
    start(app);
    check(!saw("YOU"), "works without a position");
    closes(app);
}

/// Sunrise and sunset in minutes after midnight UTC, by NOAA's own method in full
/// precision: latitude, longitude, year, month from 0, day. None where it stays dark.
const SUN: &[(f32, f32, i32, i32, i32, Option<(i32, i32)>)] = &[
    (51.4779, 0.0000, 2027, 0, 1, Some((486, 962))),
    (51.4779, 0.0000, 2027, 2, 20, Some((363, 1093))),
    (51.4779, 0.0000, 2028, 1, 29, Some((406, 1059))),
    (51.4779, 0.0000, 2027, 5, 21, Some((223, 1221))),
    (51.4779, 0.0000, 2030, 8, 3, Some((316, 1122))),
    (51.4779, 0.0000, 2045, 10, 5, Some((421, 985))),
    (40.7128, -74.0060, 2027, 0, 1, Some((740, 1299))),
    (40.7128, -74.0060, 2027, 2, 20, Some((660, 1388))),
    (40.7128, -74.0060, 2028, 1, 29, Some((691, 1367))),
    (40.7128, -74.0060, 2027, 5, 21, Some((565, 1471))),
    (40.7128, -74.0060, 2030, 8, 3, Some((625, 1405))),
    (40.7128, -74.0060, 2045, 10, 5, Some((692, 1307))),
    (-33.8568, 151.2153, 2027, 0, 1, Some((-313, 549))),
    (-33.8568, 151.2153, 2027, 2, 20, Some((-242, 487))),
    (-33.8568, 151.2153, 2028, 1, 29, Some((-258, 512))),
    (-33.8568, 151.2153, 2027, 5, 21, Some((-180, 414))),
    (-33.8568, 151.2153, 2030, 8, 3, Some((-229, 458))),
    (-33.8568, 151.2153, 2045, 10, 5, Some((-309, 507))),
    (0.0000, -78.4558, 2027, 0, 1, Some((674, 1401))),
    (0.0000, -78.4558, 2027, 2, 20, Some((678, 1405))),
    (0.0000, -78.4558, 2028, 1, 29, Some((683, 1409))),
    (0.0000, -78.4558, 2027, 5, 21, Some((672, 1399))),
    (0.0000, -78.4558, 2030, 8, 3, Some((670, 1396))),
    (0.0000, -78.4558, 2045, 10, 5, Some((654, 1381))),
    (35.6586, 139.7454, 2027, 0, 1, Some((-129, 458))),
    (35.6586, 139.7454, 2027, 2, 20, Some((-194, 532))),
    (35.6586, 139.7454, 2028, 1, 29, Some((-168, 515))),
    (35.6586, 139.7454, 2027, 5, 21, Some((-275, 600))),
    (35.6586, 139.7454, 2030, 8, 3, Some((-226, 546))),
    (35.6586, 139.7454, 2045, 10, 5, Some((-173, 462))),
    (69.6492, 18.9553, 2027, 0, 1, None),
    (69.6492, 18.9553, 2027, 2, 20, Some((285, 1021))),
    (69.6492, 18.9553, 2028, 1, 29, Some((372, 943))),
    (69.6492, 18.9553, 2027, 5, 21, Some((0, 1440))),
    (69.6492, 18.9553, 2030, 8, 3, Some((189, 1095))),
    (69.6492, 18.9553, 2045, 10, 5, Some((452, 802))),
];

fn test_sun_and_moon() {
    println!("SUN AND MOON");
    let mut worst = 0;
    let mut same = true;
    for &(lat, lon, y, m, d, want) in SUN {
        match (sunmoon::sun(sunmoon::days(y, m, d), lat, lon), want) {
            (sunmoon::Sun::Times(a, b), Some((c, e))) if e - c < 1440 => worst = worst.max((a - c).abs()).max((b - e).abs()),
            (sunmoon::Sun::Up, Some((0, 1440))) | (sunmoon::Sun::Down, None) => {}
            _ => {
                println!("       {lat} {lon} {y}-{}-{d}: {want:?}", m + 1);
                same = false;
            }
        }
    }
    check(same && worst <= 3, &format!("{} sunrises and sunsets, at most {worst} minutes off", SUN.len() * 2));
    // Eclipses only happen at a new moon (of the sun) or a full one (of the moon).
    let eclipses = [
        (2026, 7, 12, 0.0), (2027, 1, 6, 0.0), (2027, 7, 2, 0.0), (2028, 0, 26, 0.0), (2030, 5, 1, 0.0), (2045, 7, 12, 0.0),
        (2026, 2, 3, 180.0), (2028, 11, 31, 180.0), (2029, 5, 26, 180.0), (2029, 11, 20, 180.0),
    ];
    for (y, m, d, at) in eclipses {
        let off = (sunmoon::moon(sunmoon::days(y, m, d)) - at + 540.0) % 360.0 - 180.0;
        check(off.abs() < 9.0, &format!("the eclipse of {y}-{:02}-{d:02} is at the {} moon ({off:.1})", m + 1, if at == 0.0 { "new" } else { "full" }));
    }
    let halves = [(2027, 0, 1), (2033, 4, 9), (2050, 10, 20)].iter().all(|&(y, m, d)| {
        let n = sunmoon::days(y, m, d);
        (0..30).filter(|i| sunmoon::lit(sunmoon::moon(n + i)) >= 50).count().abs_diff(15) <= 2
    });
    check(halves, "it's more than half lit for half of a month");

    let app: Entry = sunmoon::entry;
    // New York's city hall.
    unsafe { POSITION = (4_071_280, -7_400_600) };
    start(app);
    check(any("UTC-5") || texts().concat().contains("UTC-5"), "the time zone comes from the longitude");
    texts().clear();
    tap(app, DOWN);
    check(saw("DEC 31 2026"), "DOWN from January 1 is December 31");
    for _ in 0..10 {
        texts().clear();
        tap(app, DOWN);
    }
    shot("sun_1_december");
    check(saw("DEC 21 2026") && (saw("7:16") || saw("7:17")) && (saw("4:31") || saw("4:32")), &format!("sunrise and sunset in New York {:?}", texts()));
    for _ in 0..6 {
        texts().clear();
        tap(app, 6);
    }
    shot("sun_2_june");
    check(saw("JUN 21 2027"), "6 goes on by a month, and into the next year");
    tap(app, POUND);
    check(texts().concat().contains("UTC-4"), "# is an hour more, for summer time");
    let (mut dark, mut stray) = (0, 0);
    for day in 0..32 {
        texts().clear();
        tap(app, UP);
        if saw("0%") {
            dark += 1;
            // Only the disc's color and the background around it.
            let disc = |x: i32, y: i32| sim().fb[(62 + y) as usize * W + (134 + x) as usize];
            let square = (-19..=19).flat_map(|y| (-19..=19).map(move |x| (x, y)));
            stray += square.filter(|&(x, y)| disc(x, y) != disc(0, 0) && disc(x, y) != disc(19, 19)).count();
        }
        if day % 4 == 0 {
            shot(&format!("sun_3_moon{day:02}"));
        }
    }
    check(dark > 0 && stray == 0, &format!("a new moon is all dark: {dark} days, {stray} lit pixels"));
    let mut ok = true;
    for _ in 0..4000 {
        texts().clear();
        tap(app, [UP, DOWN, 4, 6, STAR, POUND][random() as usize % 6]);
        let date = texts().iter().find(|t| t.len() >= 10 && t[t.len() - 5..].starts_with(" 20")).cloned().unwrap_or_default();
        let day: u32 = date.split(' ').nth(1).and_then(|d| d.parse().ok()).unwrap_or(0);
        ok &= (1..=31).contains(&day) && !(date.starts_with("FEB") && day > 29);
    }
    check(ok, "every day it shows is a day");
    closes(app);
    for (place, name) in [((6_964_920, 1_895_530), "tromso"), ((-3_385_680, 15_121_530), "sydney"), ((i32::MAX, i32::MAX), "nowhere")] {
        unsafe { POSITION = place };
        start(app);
        shot(&format!("sun_4_{name}"));
        closes(app);
    }
}

fn test_light() {
    println!("LIGHT");
    let app: Entry = light::entry;
    start(app);
    let all = |c: u16| sim().fb.iter().all(|&p| p == c);
    check(unsafe { LIGHT_HELD }, "keeps the backlight on");
    shot("light_1_open");
    frames(app, 2500);
    check(all(0xFFFF), "all white once the name is gone");
    tap(app, 2);
    frames(app, 2500);
    check(all(0xF800), "2 is all red");
    tap(app, 6);
    // Read the light back as Morse: a dot is 200 ms.
    let mut code = String::new();
    let (mut lit, mut since) = (true, 0u32);
    for _ in 0..700 {
        frames(app, 20);
        let on = sim().fb[0] == 0xFFFF;
        since += 1;
        if on != lit {
            code.push(match (lit, since) {
                (true, 0..=12) => '.',
                (true, _) => '-',
                (false, 0..=12) => '\0',
                (false, 13..=30) => ' ',
                _ => '/',
            });
            (lit, since) = (on, 0);
        }
    }
    let code = code.replace('\0', "");
    check(code.starts_with("... --- .../... --- ..."), &format!("6 blinks SOS ({code})"));
    for _ in 0..7 {
        tap(app, DOWN);
    }
    closes(app);
}

fn test_radio_talk() {
    println!("RADIO TALK");
    let app: Entry = radiotalk::entry;
    start(app);
    shot("talk_1_alphabet");
    check(saw("ALFA") && saw("HOTEL"), "opens at the alphabet");
    let mut lines = 0;
    for page in 1..=4u8 {
        tap(app, page);
        texts().clear();
        for _ in 0..40 {
            tap(app, DOWN);
        }
        shot(&format!("talk_2_page{page}"));
        let mut words: Vec<String> = texts().iter().filter(|t| t.len() > 1).cloned().collect();
        words.sort();
        words.dedup();
        lines += words.len();
        for _ in 0..40 {
            tap(app, UP);
        }
    }
    check(lines > 80, &format!("every line of every page fits ({lines} words)"));
    tap(app, 1);
    for _ in 0..40 {
        tap(app, DOWN);
    }
    check(saw("NINER") && saw("ZULU"), "the arrows reach the end");
    closes(app);
}

fn test_quiz() {
    println!("HAM QUIZ");
    let text = std::str::from_utf8(hamquiz::QUESTIONS).unwrap();
    let mut asked = std::collections::HashSet::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split('|').collect();
        // Wrapped the way a person would, to compare with what the app draws.
        let mut rows = vec![String::new()];
        for word in parts[0].split(' ') {
            let row = rows.last_mut().unwrap();
            if !row.is_empty() && row.len() + 1 + word.len() > 25 {
                rows.push(word.into());
            } else {
                if !row.is_empty() {
                    row.push(' ');
                }
                row.push_str(word);
            }
        }
        let good = parts.len() == 4 && rows.len() <= 4 && parts[1..].iter().all(|a| !a.is_empty() && a.len() <= 22);
        let differ = parts[1] != parts[2] && parts[2] != parts[3] && parts[1] != parts[3];
        if !(good && differ && line.is_ascii() && asked.insert(parts[0].to_string())) {
            check(false, &format!("a question that doesn't fit: {line}"));
        }
    }
    let n = asked.len();
    check(n >= 40, &format!("{n} questions, each with three answers that fit"));
    let app: Entry = hamquiz::entry;
    start(app);
    shot("quiz_1_question");
    let answer = |right: bool| -> u8 {
        // Finds the question by its answers on the screen, and the row of the right one.
        let shown = texts();
        let rows: Vec<String> = (0..3).map(|i| {
            let at = shown.iter().rposition(|t| *t == (i + 1).to_string()).unwrap();
            shown[at + 1].clone()
        }).collect();
        let ask: String = shown.iter().filter(|t| t.len() > 1).cloned().collect::<Vec<_>>().join(" ");
        let line = text.lines().find(|l| ask.contains(l.split('|').next().unwrap())).unwrap_or_else(|| panic!("{ask}"));
        let good = line.split('|').nth(1).unwrap();
        let mut sorted: Vec<&str> = line.split('|').skip(1).collect();
        sorted.sort();
        let mut have: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
        have.sort();
        assert_eq!(sorted, have);
        rows.iter().position(|r| (r == good) == right).unwrap() as u8 + 1
    };
    let mut places = [0; 4];
    let mut seen = std::collections::HashSet::new();
    for round in 0..2 {
        for i in 0..n {
            let first = texts().iter().filter(|t| t.len() > 8).cloned().collect::<Vec<_>>().join(" ");
            seen.insert(first);
            // The second time, one in four wrong.
            let right = round == 0 || i % 4 != 0;
            let key = answer(right);
            places[key as usize] += 1;
            after(app, key);
            if !saw(if right { "RIGHT!  MENU NEXT" } else { "NOT QUITE  MENU NEXT" }) {
                check(false, "marks an answer right or wrong");
            }
            if i == 1 || (round == 1 && i == 0) {
                shot(&format!("quiz_2_answer{round}"));
            }
            after(app, MENU);
        }
        shot(&format!("quiz_3_end{round}"));
        let want = if round == 0 { "100% RIGHT".into() } else { format!("{}% RIGHT", (n - n.div_ceil(4)) * 100 / n) };
        check(saw(&want), &format!("asks all of them once, then the score: {want}"));
        after(app, MENU);
    }
    check(places[1..].iter().all(|&p| p > n / 4), &format!("the right answer moves around {:?}", &places[1..]));
    closes(app);
}

fn test_resistor() {
    println!("RESISTOR");
    // Black 0 to white 9, gold 10 and silver 11.
    let known: [([u8; 5], bool, u64); 7] = [
        ([0, 4, 7, 2, 10], false, 470_000), ([0, 1, 0, 0, 10], false, 1_000), ([0, 2, 2, 10, 10], false, 220),
        ([0, 1, 0, 11, 10], false, 10), ([4, 9, 9, 1, 1], true, 499_000), ([1, 0, 0, 2, 1], true, 1_000_000),
        ([9, 9, 9, 9, 1], true, 99_900_000_000_000),
    ];
    for (bands, five, want) in known {
        let got = resistor::value(&bands, five);
        check(got == want, &format!("{bands:?} is {} ohms", want as f64 / 100.0));
    }
    let app: Entry = resistor::entry;
    start(app);
    check(saw("4.7K OHM") && saw("WITHIN 5%"), "opens with yellow, violet, red, gold");
    shot("resistor_1_open");
    for k in [2, 2, 1] {
        texts().clear();
        tap(app, k);
    }
    check(saw("220 OHM"), "digits choose the colors: red, red, brown");
    after(app, DOWN);
    shot("resistor_2_tolerance");
    check(saw("WITHIN 10%") || saw("WITHIN 0.05%"), &format!("arrows change the tolerance {:?}", texts()));
    after(app, STAR);
    for k in [4, 9, 9, 1, 1] {
        texts().clear();
        tap(app, k);
    }
    shot("resistor_3_five");
    check(saw("4.99K OHM") && saw("WITHIN 1%"), "five bands");
    for _ in 0..5000 {
        tap(app, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, STAR, POUND, MENU, UP, DOWN][random() as usize % 15]);
    }
    check(true, "5000 random keys");
    closes(app);
}

fn test_counter() {
    println!("COUNTER");
    let app: Entry = counter::entry;
    start(app);
    for k in [1, 1, 1, 3, 3] {
        tap(app, k);
    }
    after(app, MENU);
    shot("counter_1");
    check(texts().iter().filter(|t| *t == "3").count() == 3 && any("6"), &format!("counts {:?}", texts()));
    after(app, 0);
    check(saw("2"), "0 takes one off");
    after(app, POUND);
    check(texts().is_empty(), "a short press of # does nothing");
    app(&API, AppEvent::Key { id: POUND, kind: LONG });
    app(&API, AppEvent::Draw);
    check(texts().iter().filter(|t| *t == "0").count() == 3, "holding it clears that one");
    tap(app, 0);
    check(!any("4294967295"), "it doesn't go below 0");
    closes(app);
}

fn test_dice() {
    println!("DICE");
    let app: Entry = dice::entry;
    start(app);
    shot("dice_1_open");
    let sides = [6u32, 4, 8, 10, 12, 20, 100, 2];
    for (kind, &n) in sides.iter().enumerate() {
        if kind > 0 {
            tap(app, DOWN);
        }
        tap(app, 1);
        let mut seen = std::collections::HashMap::new();
        let rolls = 60 * n.max(6);
        for _ in 0..rolls {
            sim().now += random() % 5000;
            tap(app, MENU);
            texts().clear();
            frames(app, 700);
            let last = texts().iter().rev().find(|t| t.starts_with("TOTAL ") || t.ends_with(" HEADS")).unwrap().clone();
            let v: u32 = last.trim_start_matches("TOTAL ").trim_end_matches(" HEADS").parse().unwrap();
            *seen.entry(v).or_insert(0u32) += 1;
        }
        let want: Vec<u32> = if n == 2 { vec![0, 1] } else { (1..=n).collect() };
        let fair = rolls / want.len() as u32;
        let (low, high) = (seen.values().min().unwrap(), seen.values().max().unwrap());
        let all = want.iter().all(|v| seen.contains_key(v)) && seen.len() == want.len();
        check(all && *high < fair * 2 && *low * 3 > fair, &format!("D{n}: every side, about as often ({low} to {high} times, {fair} expected)"));
    }
    for count in 1..=6 {
        tap(app, UP);
        tap(app, count);
        tap(app, MENU);
        frames(app, 200);
        frames(app, 600);
        shot(&format!("dice_2_{count}"));
    }
    closes(app);
}
