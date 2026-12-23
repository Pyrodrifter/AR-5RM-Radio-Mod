//! Tests for the GAME VAULT folder. The games are played by simple players that press the
//! same keys a person would.

use super::folder_apps::{closes, start};
use super::new_apps::{frames, random, saw, tap};
use super::*;
use game_kit::Rng;
use std::collections::{HashSet, VecDeque};

const PRESS: u8 = 0;
const RELEASE: u8 = 1;
const STAR: u8 = 10;
const MENU: u8 = 12;
const UP: u8 = 14;
const DOWN: u8 = 15;

pub fn test() {
    test_chess();
    test_muncher();
    test_sky_shield();
    test_golf();
    test_cannons();
    test_night_drive();
    test_five_dice();
    test_gems();
    test_caverns();
    test_poker();
}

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

/// Holds just these keys, and lets go of the others.
fn hold(app: Entry, held: &mut Vec<u8>, want: &[u8]) {
    for k in held.iter().filter(|k| !want.contains(k)) {
        app(&API, AppEvent::Key { id: *k, kind: RELEASE });
    }
    for k in want.iter().filter(|k| !held.contains(k)) {
        app(&API, AppEvent::Key { id: *k, kind: PRESS });
    }
    *held = want.to_vec();
}

fn set_up(fen: &str) -> chess::Pos {
    let mut p = chess::Pos { b: [0; 128], side: 1, castle: 0, ep: 0x88, quiet: 0 };
    let parts: Vec<&str> = fen.split(' ').collect();
    for (row, line) in parts[0].split('/').enumerate() {
        let mut file = 0;
        for c in line.chars() {
            if let Some(n) = c.to_digit(10) {
                file += n as usize;
            } else {
                let kind = "PNBRQK".find(c.to_ascii_uppercase()).unwrap() as i8 + 1;
                p.b[(7 - row) * 16 + file] = if c.is_uppercase() { kind } else { -kind };
                file += 1;
            }
        }
    }
    p.side = if parts[1] == "w" { 1 } else { -1 };
    for (i, c) in "KQkq".chars().enumerate() {
        p.castle |= (parts[2].contains(c) as u8) << i;
    }
    if parts[3] != "-" {
        let b = parts[3].as_bytes();
        p.ep = (b[1] - b'1') * 16 + b[0] - b'a';
    }
    p
}

fn test_chess() {
    println!("CHESS");
    // Known numbers of games (chessprogramming.org). Only positions where no pawn arrives,
    // because this game makes only queens.
    let known = [
        ("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -", 5, 4_865_609u64),
        ("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -", 3, 97_862),
        ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -", 5, 674_624),
        ("r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - -", 4, 3_894_594),
    ];
    let counts: Vec<bool> = std::thread::scope(|t| {
        let jobs: Vec<_> = known.iter().map(|&(fen, depth, want)| t.spawn(move || {
            let mut p = set_up(fen);
            let before = p.b;
            let n = chess::count(&mut p, &mut chess::Lists::new(), depth);
            if n != want { println!("    {fen}: {n}, not {want}"); }
            n == want && p.b == before
        })).collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    check(counts.iter().all(|&c| c), "counts of games match the known ones, four positions, up to 4.9 million");
    let app: Entry = chess::entry;
    start(app);
    shot("chess_1_open");
    check(unsafe { LIGHT_HELD }, "the light stays on");
    let go = |to: u8| {
        for _ in 0..8 { if chess::now().2 & 7 < to & 7 { tap(app, 6); } }
        for _ in 0..8 { if chess::now().2 & 7 > to & 7 { tap(app, 4); } }
        for _ in 0..8 { if chess::now().2 >> 4 < to >> 4 { tap(app, UP); } }
        for _ in 0..8 { if chess::now().2 >> 4 > to >> 4 { tap(app, DOWN); } }
        tap(app, 5);
    };
    let mv = |name: &str| {
        let b = name.as_bytes();
        go((b[1] - b'1') * 16 + b[0] - b'a');
        go((b[3] - b'1') * 16 + b[2] - b'a');
    };
    let wait = || for _ in 0..400 { if chess::now().1 != chess::Phase::Radio { break; } frames(app, 16); };
    tap(app, 5);
    let start = *chess::now().0;
    mv("e2e5");
    check(chess::now().1 == chess::Phase::You, "a move that isn't allowed doesn't count");
    texts().clear();
    go(0x34);
    check(chess::now().1 == chess::Phase::Radio && saw("RADIO") && chess::now().0.b[0x34] == 1, "then it's the radio's turn");
    shot("chess_2_thinks");
    wait();
    check(chess::now().1 == chess::Phase::You && chess::now().0.b.iter().filter(|&&b| b != 0).count() == 32 && (0x50..0x78).any(|i| i & 0x88 == 0 && start.b[i] != chess::now().0.b[i]), "it answers");
    shot("chess_3_answer");
    tap(app, STAR);
    check(chess::now().0.b[0x14] == 1 && chess::now().0.b[0x34] == 0, "* takes it back");
    // Mate in one, castling and taking in passing, from the keys.
    *chess::now().0 = set_up("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - -");
    mv("d1d8");
    check(chess::now().1 == chess::Phase::Over && saw("CHECKMATE. YOU WIN"), "mate");
    shot("chess_4_mate");
    let again = || { tap(app, 0); tap(app, 5); };
    again();
    *chess::now().0 = set_up("k7/8/8/2p5/8/8/8/R3K2R w KQ -");
    mv("e1g1");
    check(chess::now().0.b[6] == 6 && chess::now().0.b[5] == 4 && chess::now().0.b[7] == 0, "castling");
    wait();
    tap(app, MENU);
    shot("chess_5_menu");
    check(saw("MENU GO ON"), "MENU has the levels");
    tap(app, MENU);
    check(chess::now().1 == chess::Phase::You, "and back to the game");
    *chess::now().0 = set_up("k7/8/8/3pP3/8/8/8/K7 w - d6");
    mv("e5d6");
    check(chess::now().0.b[0x43] == 0 && chess::now().0.b[0x53] == 1, "taking in passing");
    wait();
    *chess::now().0 = set_up("8/P6k/8/8/8/8/8/K7 w - -");
    mv("a7a8");
    check(chess::now().0.b[0x70] == 5, "a pawn becomes a queen");
    wait();
    *chess::now().0 = set_up("7k/5Q2/8/8/8/8/8/K7 w - -");
    mv("a1a2");
    check(saw("STALEMATE: A DRAW"), "stalemate");
    again();
    // The radio sees a mate in one and a free queen.
    let radio_does = |fen: &str, level: u8| {
        tap(app, MENU);
        for _ in 0..3 { if !texts().concat().contains(&format!("< LEVEL {level} >")) { texts().clear(); tap(app, UP); } }
        tap(app, 5);
        *chess::now().0 = set_up(fen);
        chess::now().0.side = 1;
        texts().clear();
    };
    radio_does("3r2k1/5ppp/8/8/8/8/5PPP/P5K1 w - -", 2);
    mv("a1a2");
    wait();
    check(chess::now().1 == chess::Phase::Over && saw("CHECKMATE") && !saw("YOU WIN"), "it finds a mate");
    again();
    radio_does("6k1/5ppp/8/3p4/4Q3/8/5PPP/P5K1 w - -", 2);
    mv("a1a2");
    wait();
    check(chess::now().0.b[0x34] == -1, "it takes a queen that's left");
    // Against a player that moves by chance, at each level.
    let mut results = Vec::new();
    for game in 0..9u32 {
        start_at(app, game);
        for _ in 0..(game + 2) % 3 { tap(app, UP); }
        tap(app, 5);
        let mut n = 0;
        while chess::now().1 != chess::Phase::Over && n < 150 {
            let moves: Vec<_> = chess::allowed(chess::now().0).collect();
            let m = moves[random() as usize % moves.len()];
            go(m.0);
            go(m.1);
            wait();
            n += 1;
            if game == 3 && n == 5 { shot("chess_6_game"); }
            let kings = chess::now().0.b.iter().filter(|b| b.abs() == 6).count();
            if kings != 2 { results.push("lost a king"); break; }
        }
        let words = chess::now().3;
        results.push(if n == 150 { "150 moves" } else if words == b"CHECKMATE" { "radio" } else if words.starts_with(b"CHECKMATE.") { "you" } else { "draw" });
    }
    check(results.iter().filter(|r| **r == "radio").count() >= 6 && !results.contains(&"you"), &format!("it beats a player who moves by chance: {results:?}"));
    closes(app);
}

fn test_muncher() {
    println!("MUNCHER");
    let app: Entry = muncher::entry;
    start(app);
    shot("munch_1_open");
    let near = |c: i16, r: i16| [(2u8, 0, -1), (8, 0, 1), (4, -1, 0), (6, 1, 0)].map(|(k, dx, dy)| (k, (c + dx).rem_euclid(20), r + dy));
    let mut seen = HashSet::from([(9i16, 9i16)]);
    let mut todo = VecDeque::from([(9i16, 9i16)]);
    while let Some((c, r)) = todo.pop_front() {
        for (_, c, r) in near(c, r) {
            if muncher::free(c, r) && seen.insert((c, r)) {
                todo.push_back((c, r));
            }
        }
    }
    let dots = muncher::now().2;
    let all = (0..260).filter(|&i| dots[i] > 0).all(|i| seen.contains(&((i % 20) as i16, (i / 20) as i16)));
    let count = dots.iter().filter(|&&d| d > 0).count();
    check(all && count > 80, &format!("all {count} dots can be reached"));
    tap(app, 4);
    frames(app, 60_000);
    check(!muncher::now().6 && saw("MENU AGAIN"), "who does nothing is caught");
    let mut best = (0, 0);
    let mut inside = true;
    for game in 0..4 {
        start_at(app, game);
        tap(app, 4);
        for _ in 0..40_000 {
            let ((x, y), them, dots, level, _, score, on) = muncher::now();
            if !on && saw("MENU AGAIN") {
                break;
            }
            best = best.max((level, score));
            let (c, r) = (((x + 4).div_euclid(8)).rem_euclid(20), (y + 4) / 8);
            inside &= muncher::free(c, r) && them.iter().all(|t| muncher::free((t.0 + 4).div_euclid(8), (t.1 + 4) / 8));
            if x % 8 != 0 || y % 8 != 0 {
                frames(app, 16);
                continue;
            }
            // How long each place takes for a ghost that bites, and for you.
            let mut danger = vec![99i32; 260];
            let mut todo = VecDeque::new();
            for t in them.iter().filter(|t| t.2) {
                let (c, r) = (((t.0 + 4) / 8).clamp(0, 19), (t.1 + 4) / 8);
                danger[(r * 20 + c) as usize] = 0;
                todo.push_back((c, r));
            }
            while let Some((c, r)) = todo.pop_front() {
                let d = danger[(r * 20 + c) as usize] + 1;
                for (_, c, r) in near(c, r) {
                    if muncher::free(c, r) && danger[(r * 20 + c) as usize] > d {
                        danger[(r * 20 + c) as usize] = d;
                        todo.push_back((c, r));
                    }
                }
            }
            let mut first = vec![(0u8, 0i32); 260];
            let mut todo = VecDeque::from([(c, r)]);
            first[(r * 20 + c) as usize].0 = 99;
            let (mut go, mut away) = (0, (danger[(r * 20 + c) as usize], 0));
            while let Some((c, r)) = todo.pop_front() {
                let (from, d) = first[(r * 20 + c) as usize];
                let i = (r * 20 + c) as usize;
                if d > 0 && d < 12 && danger[i] - d > away.0 {
                    away = (danger[i] - d, from);
                }
                // A dot counts only if there's still room to get away from it.
                if d > 0 && dots[i] > 0 && danger[i] > d + 2 {
                    go = from;
                    break;
                }
                for (k, c, r) in near(c, r) {
                    let i = (r * 20 + c) as usize;
                    if muncher::free(c, r) && first[i].0 == 0 && danger[i] > d + 2 {
                        first[i] = (if d == 0 { k } else { from }, d + 1);
                        todo.push_back((c, r));
                    }
                }
            }
            if go == 0 {
                go = away.1;
            }
            if go > 0 {
                app(&API, AppEvent::Key { id: go, kind: PRESS });
            }
            if game == 0 && score > 30 && best.1 < 60 {
                shot("munch_2_play");
            }
            if them.iter().any(|t| !t.2) && game == 1 {
                shot("munch_3_scared");
            }
            frames(app, 16);
        }
    }
    check(inside, "nobody walks through a wall");
    check(best.0 >= 2, &format!("a careful player gets to level {} with {} points", best.0, best.1));
    shot("munch_4_over");
    tap(app, MENU);
    closes(app);
}

fn test_sky_shield() {
    println!("SKY SHIELD");
    let app: Entry = skyshield::entry;
    start(app);
    shot("shield_1_open");
    tap(app, 0);
    frames(app, 200_000);
    check(!skyshield::now().6 && saw("ALL TOWNS ARE GONE"), "who does nothing loses every town");
    shot("shield_2_over");
    let (mut waves, mut points, mut busy) = (0, 0, 0);
    for game in 0..3 {
        start_at(app, game);
        tap(app, 0);
        let mut held = Vec::new();
        let mut last = 0;
        for i in 0..14_000 {
            let (rockets, aim, _, wave, score, shots, on) = skyshield::now();
            if !on { break; }
            (waves, points) = (waves.max(wave), points.max(score));
            // The lowest rocket, and where it is when the shot arrives.
            let low = rockets.iter().flatten().max_by_key(|r| r[1]);
            if let Some(r) = low {
                let mut to = (0, 0);
                let mut t = 20;
                for _ in 0..5 {
                    to = ((r[0] + r[2] * t) / 256, (r[1] + r[3] * t) / 256);
                    let away = ((to.0 - aim.0 as i32).abs().max((to.1 - aim.1 as i32).abs()) / 3).max(0);
                    t = away + skyshield::flight(to.0 as i16, to.1.min(100) as i16) as i32 + 10;
                }
                let (dx, dy) = (to.0 as i16 - aim.0, (to.1 as i16).clamp(23, 102) - aim.1);
                let row = if dy > 1 { 2 } else if dy < -1 { 0 } else { 1 };
                let col = if dx > 1 { 3 } else if dx < -1 { 1 } else { 2 };
                let k = row * 3 + col;
                hold(app, &mut held, if k == 5 { &[] } else { std::slice::from_ref(&k) });
                if k == 5 && shots < 3 && i - last > 40 {
                    tap(app, 0);
                    last = i;
                }
            }
            let much = rockets.iter().flatten().filter(|r| r[1] > 30 * 256).count() * 2 + shots as usize;
            if much > busy && shots > 0 {
                busy = much; shot("shield_3_play"); }
            frames(app, 16);
        }
        hold(app, &mut held, &[]);
    }
    check(waves >= 4 && points > 300, &format!("a player gets to wave {waves} with {points} points"));
    closes(app);
}

/// The fewest putts for a hole, and one way to do it.
fn best_putts(h: &golf::Hole, most: usize) -> Option<Vec<(u8, u8)>> {
    let mut seen = HashSet::new();
    let mut now = vec![(golf::tee(h), Vec::new())];
    for _ in 0..most {
        let mut next = Vec::new();
        for (ball, way) in &now {
            for hard in 1..=12u8 {
                for dir in 0..=255u8 {
                    let mut b = *ball;
                    golf::putt(&mut b, dir, hard);
                    let mut end = golf::Now::Rolls;
                    while end == golf::Now::Rolls {
                        end = golf::roll(h, &mut b);
                    }
                    let mut way: Vec<(u8, u8)> = way.clone();
                    way.push((dir, hard));
                    if end == golf::Now::In {
                        return Some(way);
                    }
                    if end == golf::Now::Stopped && seen.insert((b.x >> 14, b.y >> 14)) {
                        next.push((b, way));
                    }
                }
            }
        }
        now = next;
    }
    None
}

fn test_golf() {
    println!("MINI GOLF");
    let app: Entry = golf::entry;
    let ways: Vec<Option<Vec<(u8, u8)>>> = std::thread::scope(|t| {
        let jobs: Vec<_> = golf::HOLES.iter().map(|h| t.spawn(move || best_putts(h, 4))).collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    let fewest: Vec<usize> = ways.iter().map(|w| w.as_ref().map_or(99, |w| w.len())).collect();
    check(ways.iter().zip(&golf::HOLES).all(|(w, h)| w.as_ref().map_or(false, |w| w.len() < h.par as usize)), &format!("every hole can be done under par: {fewest:?}"));
    start(app);
    shot("golf_1_open");
    tap(app, 0);
    let mut done = 0;
    for (n, way) in ways.iter().enumerate() {
        let Some(way) = way else { break };
        shot(&format!("golf_hole{}", n + 1));
        for &(dir, hard) in way {
            while golf::now().2 != dir {
                key(app, if dir.wrapping_sub(golf::now().2) < 128 { 6 } else { 4 }, PRESS);
                key(app, 6, RELEASE);
                key(app, 4, RELEASE);
            }
            while golf::now().3 < hard { tap(app, UP); }
            while golf::now().3 > hard { tap(app, DOWN); }
            tap(app, 5);
            for _ in 0..2000 {
                if golf::now().5 || saw("ANY KEY") { break; }
                frames(app, 32);
            }
        }
        if golf::now().0 != n || golf::now().5 { break; }
        done += 1;
        if n == 2 { shot("golf_2_in"); }
        texts().clear();
        tap(app, 0);
    }
    check(done == 9 && saw("18 PUTTS") && saw("PAR IS 28"), &format!("{done} holes played with the keys"));
    shot("golf_3_results");
    tap(app, MENU);
    // The field is as before after all the aiming.
    let clean = sim().fb.clone();
    for _ in 0..256 { tap(app, 6); }
    let mut odd = clean.iter().zip(&sim().fb).filter(|(a, b)| a != b).count();
    for _ in 0..3 { tap(app, DOWN); tap(app, UP); }
    odd += clean.iter().zip(&sim().fb).filter(|(a, b)| a != b).count();
    check(odd == 0, &format!("aiming all the way round leaves nothing behind ({odd} dots)"));
    key(app, 6, PRESS);
    frames(app, 1500);
    key(app, 6, RELEASE);
    check(golf::now().2 > 25, "holding a key keeps turning");
    // Into the water on the eighth.
    let h = &golf::HOLES[7];
    let mut b = golf::tee(h);
    golf::putt(&mut b, 0, 9);
    let mut end = golf::Now::Rolls;
    while end == golf::Now::Rolls { end = golf::roll(h, &mut b); }
    check(end == golf::Now::Wet, "straight ahead on the eighth is wet");
    closes(app);
}

fn test_cannons() {
    println!("CANNONS");
    let app: Entry = cannons::entry;
    start(app);
    shot("cannon_1_open");
    let (mut won, mut lost, mut shots) = (0, 0, 0);
    let (mut idle, mut flat) = (0, true);
    for game in 0..12 {
        start_at(app, game);
        let hills = cannons::now().0;
        flat &= (6..=22).all(|x| hills[x] == hills[14]) && (137..=153).all(|x| hills[x] == hills[145]) && hills.iter().all(|&h| (56..=122).contains(&h));
        tap(app, 0);
        for turn in 0..60 {
            if cannons::now().5 { break; }
            let (hills, wind, _, _, _, _) = cannons::now();
            // Tries every angle and force in its head. In the last games it doesn't aim.
            let mut best = (999, 32, 60);
            for up in 8..60u8 {
                for hard in 20..=100 {
                    let mut s = cannons::fire(hills, 0, up, hard);
                    let hit = loop { if let Some(h) = cannons::fly(hills, &mut s, wind) { break h; } };
                    best = best.min(((hit.0 - 145).abs() as i32, up, hard));
                }
            }
            let miss = [6i32, -4, 2, 0][turn.min(3)];
            let (up, hard) = if game < 8 { (best.1, (best.2 + miss).clamp(5, 100)) } else { (60, 20) };
            while cannons::now().2 .0 < up { tap(app, 4); }
            while cannons::now().2 .0 > up { tap(app, 6); }
            while cannons::now().2 .1 < hard { tap(app, UP); }
            while cannons::now().2 .1 > hard { tap(app, DOWN); }
            if game == 0 && turn == 0 { shot("cannon_2_aim"); }
            tap(app, 5);
            shots += 1;
            for i in 0..2000 {
                if cannons::now().4 || cannons::now().5 { break; }
                if game == 1 && turn == 0 && i == 18 { shot("cannon_3_flies"); }
                frames(app, 32);
            }
        }
        let health = cannons::now().3;
        if game < 8 { if health[0] > 0 { won += 1 } else { lost += 1 } } else { idle += (health[0] == 0) as u32; }
    }
    shot("cannon_4_over");
    check(flat, "12 fields of hills with level places");
    check(won >= 2 && won + lost == 8, &format!("a good player wins {won} of 8, in {shots} shots"));
    check(idle == 4, "who never hits always loses");
    closes(app);
}

fn test_night_drive() {
    println!("NIGHT DRIVE");
    let app: Entry = nightdrive::entry;
    start(app);
    shot("drive_1_open");
    tap(app, 0);
    frames(app, 120_000);
    let alone = nightdrive::now().0;
    check(!nightdrive::now().5 && saw("OUT OF TIME"), &format!("without steering it's over after {alone}"));
    shot("drive_2_over");
    let mut best = (0, 0);
    for game in 0..3 {
        start_at(app, game);
        tap(app, 0);
        let mut held = Vec::new();
        for i in 0..40_000 {
            let (far, _, x, cars, checks, on, curve) = nightdrive::now();
            if !on { break; }
            best = best.max((far, checks));
            // The free lane that's nearest.
            let lanes = [-18, 0, 18];
            let bad = |lane: i32| cars.iter().any(|c| c.0 > 30 && c.0 < 420 && (c.1 - lane).abs() < 16);
            let to = lanes.into_iter().filter(|&l| !bad(l)).min_by_key(|l| (l - x).abs()).unwrap_or(0);
            let _ = curve;
            let k: &[u8] = if x < to - 2 { &[6] } else if x > to + 2 { &[4] } else { &[] };
            hold(app, &mut held, k);
            if game == 0 && (i == 300 || i == 700 || i == 1100) { shot(&format!("drive_3_road{i}")); }
            frames(app, 16);
        }
        hold(app, &mut held, &[]);
    }
    check(best.0 > alone * 2 && best.1 >= 3, &format!("a driver gets {} far, {} checkpoints", best.0, best.1));
    tap(app, MENU);
    tap(app, 0);
    key(app, 6, PRESS);
    frames(app, 8_000);
    key(app, 6, RELEASE);
    check(nightdrive::now().1 <= 44, "beside the road it's slow");
    shot("drive_4_grass");
    key(app, 8, PRESS);
    frames(app, 1_000);
    check(nightdrive::now().1 == 0, "8 brakes");
    key(app, 8, RELEASE);
    closes(app);
}

fn test_five_dice() {
    println!("FIVE DICE");
    // Every throw there is, against rules written down another way.
    let mut bad = 0;
    for n in 0..7776u32 {
        let dice = [n % 6, n / 6 % 6, n / 36 % 6, n / 216 % 6, n / 1296].map(|d| d as u8 + 1);
        let mut s = dice;
        s.sort();
        let sum: u8 = dice.iter().sum();
        let count = |v: u8| dice.iter().filter(|&&d| d == v).count();
        let mut groups: Vec<usize> = (1..=6).map(count).filter(|&c| c > 0).collect();
        groups.sort();
        let has = |r: std::ops::RangeInclusive<u8>| r.into_iter().all(|v| s.contains(&v));
        let four = has(1..=4) || has(2..=5) || has(3..=6);
        let five = has(1..=5) || has(2..=6);
        let most = *groups.last().unwrap();
        let mut want: Vec<u8> = (1..=6).map(|v| v * count(v) as u8).collect();
        want.extend([if most >= 3 { sum } else { 0 }, if most >= 4 { sum } else { 0 }, if groups == [2, 3] || most == 5 { 25 } else { 0 },
            if four { 30 } else { 0 }, if five { 40 } else { 0 }, if most == 5 { 50 } else { 0 }, sum]);
        bad += (0..13).filter(|&i| fivedice::points(&dice, i) != want[i]).count();
    }
    check(bad == 0, "all 7776 throws count right on all 13 lines");
    let app: Entry = fivedice::entry;
    start(app);
    shot("dice5_1_open");
    tap(app, 0);
    tap(app, MENU);
    check(fivedice::now().2[0] == 255, "nothing to write before a roll");
    let mut sums = Vec::new();
    let mut kept = true;
    for game in 0..20 {
        for turn in 0..13 {
            tap(app, 0);
            for _ in 0..2 {
                // Keeps what there's most of.
                let dice = fivedice::now().0;
                let best = (1..=6u8).max_by_key(|v| dice.iter().filter(|d| *d == v).count()).unwrap();
                for i in 0..5 {
                    if (dice[i] == best) != fivedice::now().4[i] { tap(app, i as u8 + 1); }
                }
                if game == 0 && turn == 3 { shot("dice5_2_keep"); }
                tap(app, 0);
                kept &= (0..5).all(|i| dice[i] != best || fivedice::now().0[i] == best);
            }
            let rolled = fivedice::now().0;
            tap(app, 0);
            kept &= fivedice::now().0 == rolled;
            let (dice, _, card, ..) = fivedice::now();
            let line = (0..13).filter(|&i| card[i] == 255).max_by_key(|&i| fivedice::points(&dice, i)).unwrap();
            while fivedice::now().3 != line { tap(app, DOWN); }
            texts().clear();
            tap(app, MENU);
            if fivedice::now().2[line] != fivedice::points(&dice, line) { kept = false; }
        }
        let sum = fivedice::total(&fivedice::now().2).0;
        kept &= saw(&format!("{sum} POINTS"));
        sums.push(sum);
        if game == 0 { shot("dice5_3_over"); }
        tap(app, MENU);
    }
    check(kept, "keeps the dice it should, rolls three times, and adds up");
    let mean = sums.iter().sum::<u32>() / 20;
    check((100..300).contains(&mean), &format!("20 games of {mean} points on average"));
    let mut card = [255u8; 13];
    card[..6].copy_from_slice(&[3, 6, 9, 12, 15, 18]);
    check(fivedice::total(&card) == (98, true) && { card[0] = 2; fivedice::total(&card) == (62, false) }, "63 in the upper lines give 35 more");
    closes(app);
}

fn test_gems() {
    println!("GEMS");
    let app: Entry = gems::entry;
    start(app);
    shot("gems_1_open");
    tap(app, 0);
    let mut marks = [false; 64];
    let (mut good, mut sums) = (true, Vec::new());
    for game in 0..3 {
        for n in 0..60 {
            let (b, _, swaps, _, waits, over) = gems::now();
            if over { break; }
            good &= waits && gems::alike(b, &mut marks) == 0 && b.iter().all(|&v| (1..=6).contains(&v)) && swaps == 40 - n;
            // The swap that clears the most.
            let mut best = (0, 0, 0u8);
            for i in 0..64 {
                for (step, k, room) in [(1, 6u8, i % 8 < 7), (8, 8, i / 8 < 7)] {
                    if room {
                        b.swap(i, i + step);
                        best = best.max((gems::alike(b, &mut marks), i, k));
                        b.swap(i, i + step);
                    }
                }
            }
            good &= best.0 >= 3;
            while gems::now().1 % 8 < best.1 % 8 { tap(app, 6); }
            while gems::now().1 % 8 > best.1 % 8 { tap(app, 4); }
            while gems::now().1 / 8 < best.1 / 8 { tap(app, 8); }
            while gems::now().1 / 8 > best.1 / 8 { tap(app, 2); }
            tap(app, 5);
            tap(app, best.2);
            if game == 0 && n == 4 { frames(app, 80); shot("gems_2_blink"); }
            for _ in 0..3000 {
                if gems::now().4 || gems::now().5 { break; }
                frames(app, 16);
            }
        }
        good &= gems::now().5 && saw("POINTS");
        sums.push(gems::now().3);
        if game == 0 { shot("gems_3_over"); }
        tap(app, MENU);
        tap(app, 0);
    }
    check(good, &format!("three games of 40 swaps, {sums:?} points"));
    // A swap that gives nothing goes back.
    let b = *gems::now().0;
    let (i, k) = (0..64).flat_map(|i| [(i, 1usize, 6u8), (i, 8, 8)]).find(|&(i, step, _)| {
        let mut c = b;
        if step == 1 && i % 8 == 7 || i + step > 63 { return false; }
        c.swap(i, i + step);
        gems::alike(&c, &mut marks) == 0 && b[i] != b[i + step]
    }).map(|(i, _, k)| (i, k)).unwrap();
    while gems::now().1 % 8 != i % 8 { tap(app, if gems::now().1 % 8 < i % 8 { 6 } else { 4 }); }
    while gems::now().1 / 8 != i / 8 { tap(app, if gems::now().1 / 8 < i / 8 { 8 } else { 2 }); }
    tap(app, 5);
    tap(app, k);
    let swapped = *gems::now().0 != b;
    frames(app, 500);
    check(swapped && *gems::now().0 == b && gems::now().2 == 40 && gems::now().1 == i, "a swap that gives nothing goes back and costs nothing");
    closes(app);
}

fn test_caverns() {
    println!("CAVERNS");
    let app: Entry = caverns::entry;
    start(app);
    shot("cave_1_open");
    let passable = |v: u8| v & 0x7F != caverns::ROCK;
    // The first step towards the nearest place where `goal` is true.
    fn way(s: &caverns::State, open: impl Fn(usize) -> bool, goal: impl Fn(usize) -> bool) -> Option<(u8, usize)> {
        let mut from = vec![0u8; 260];
        let mut todo = VecDeque::from([(s.at as usize, 0u8)]);
        from[s.at as usize] = 99;
        while let Some((at, first)) = todo.pop_front() {
            if first > 0 && goal(at) { return Some((first, at)); }
            for (k, to) in [(2u8, at.wrapping_sub(20)), (8, at + 20), (4, at.wrapping_sub(1)), (6, at + 1)] {
                if to < 260 && from[to] == 0 && (open(to) || goal(to)) {
                    from[to] = 1;
                    todo.push_back((to, if first > 0 { first } else { k }));
                }
            }
        }
        None
    }
    let (mut won, mut floors, mut reach, mut stuck) = (0, Vec::new(), true, 0);
    for game in 0..60 {
        start_at(app, game);
        tap(app, 0);
        let mut floor = 0;
        let mut lifts = 0;
        for i in 0..6000 {
            let s = caverns::now();
            if s.phase != caverns::Phase::Play { break; }
            if s.floor != floor {
                floor = s.floor;
                lifts += 1;
                let end = if floor == caverns::DEEPEST { caverns::CROWN } else { caverns::STAIRS };
                reach &= way(s, |i| passable(s.map[i]), |i| s.map[i] & 0x7F == end).is_some();
                reach &= (0..20).all(|x| s.map[x] & 0x7F == 0 && s.map[240 + x] & 0x7F == 0) && (0..13).all(|y| s.map[y * 20] & 0x7F == 0 && s.map[y * 20 + 19] & 0x7F == 0);
            }
            if i == 5999 { stuck += 1; }
            let seen = |i: usize| s.map[i] & caverns::SEEN != 0;
            let beast = |i: usize| s.beasts.iter().any(|m| m.health > 0 && m.at as usize == i && caverns::sees(s, m.at));
            if s.health * 2 < s.most && s.potions > 0 {
                tap(app, 5);
                continue;
            }
            let end = |i: usize| matches!(s.map[i] & 0x7F, caverns::STAIRS | caverns::CROWN);
            let open = |i: usize| seen(i) && passable(s.map[i]) && !end(i) && !beast(i);
            // Fights what it sees, then takes what lies about, then looks for more, then goes down.
            let go = way(s, open, beast)
                .or_else(|| way(s, open, |i| seen(i) && (caverns::POTION..caverns::CROWN).contains(&(s.map[i] & 0x7F))))
                .or_else(|| way(s, open, |i| open(i) && [i - 20, i + 20, i - 1, i + 1].iter().any(|&n| !seen(n))))
                .or_else(|| way(s, open, |i| seen(i) && end(i)));
            let Some((k, _)) = go else { stuck += 1; break };
            tap(app, k);
            if s.floor == 3 && s.beasts.iter().filter(|m| m.health > 0 && caverns::sees(s, m.at)).count() > 1 { shot("cave_2_fight"); }
        }
        let s = caverns::now();
        won += (s.phase == caverns::Phase::Won) as u32;
        if s.phase == caverns::Phase::Won && won == 1 { shot("cave_3_won"); }
        floors.push(s.floor);
        let _ = lifts;
    }
    shot("cave_4_end");
    check(reach && stuck == 0, &format!("every floor is closed and has a way down ({stuck} stuck)"));
    let mean = floors.iter().map(|&f| f as f64).sum::<f64>() / floors.len() as f64;
    check((6..=48).contains(&won), &format!("a careful player gets the crown in {won} of 60 games, floor {mean:.1} on average"));
    closes(app);
}

fn test_poker() {
    println!("VIDEO POKER");
    // All 2,598,960 hands. The known counts, with jacks or better taken from all pairs.
    let counts: Vec<[u32; 10]> = std::thread::scope(|t| {
        let jobs: Vec<_> = (0..48u8).map(|a| t.spawn(move || {
            let mut n = [0; 10];
            for b in a + 1..52 { for c in b + 1..52 { for d in c + 1..52 { for e in d + 1..52 {
                n[poker::hand(&[d, a, e, c, b])] += 1;
            } } } }
            n
        })).collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    let sum = |i: usize| counts.iter().map(|n| n[i]).sum::<u32>();
    let all: Vec<u32> = (0..10).map(sum).collect();
    check(all == [2_062_860, 337_920, 123_552, 54_912, 10_200, 5_108, 3_744, 624, 36, 4], &format!("all 2,598,960 hands: {all:?}"));
    let app: Entry = poker::entry;
    start(app);
    shot("poker_1_open");
    let mut good = true;
    let mut rng = Rng(9);
    for n in 0..3000 {
        let before = poker::now().1;
        for _ in 0..rng.below(3) { tap(app, UP); }
        let bet = poker::now().2.min(before.max(1));
        let before = if before == 0 { 100 } else { before };
        tap(app, 0);
        let bet = if poker::now().1 + bet == before { bet } else { 1 };
        good &= poker::now().1 + bet == before && poker::now().3;
        let cards = *poker::now().0;
        // Keeps pairs and high cards.
        let keep: Vec<usize> = (0..5).filter(|&i| cards[i] % 13 >= 9 || cards.iter().filter(|&&c| c % 13 == cards[i] % 13).count() > 1).collect();
        for &i in &keep { tap(app, i as u8 + 1); }
        if n == 1 { shot("poker_2_keep"); }
        texts().clear();
        tap(app, 0);
        let (after, points, _, _, was, won) = poker::now();
        good &= keep.iter().all(|&i| after[i] == cards[i]) && after.iter().collect::<HashSet<_>>().len() == 5;
        good &= (0..5).all(|i| keep.contains(&i) || !cards.contains(&after[i]));
        good &= was as usize == poker::hand(after) && points == before - bet + won;
        if won > 0 && n > 3 && sim().ptt_calls == 0 && was >= 3 { shot("poker_3_won"); }
    }
    check(good, "3000 hands: keeps, changes, and pays right");
    closes(app);
}
