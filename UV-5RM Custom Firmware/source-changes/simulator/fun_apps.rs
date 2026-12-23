//! Tests for the FUN BOX folder, and for UNITS and COAX in FIELD KIT.

use super::folder_apps::{after, any, closes, start};
use super::new_apps::{frames, random, saw, tap};
use super::*;

const PRESS: u8 = 0;
const RELEASE: u8 = 1;
const STAR: u8 = 10;
const POUND: u8 = 11;
const MENU: u8 = 12;
const UP: u8 = 14;
const DOWN: u8 = 15;

pub fn test() {
    test_echo();
    test_reaction();
    test_tic_tac_toe();
    test_switches();
    test_maze();
    test_life();
    test_secret_word();
    test_lander();
    test_blackjack();
    test_show();
    test_units();
    test_coax();
}

fn px(x: i16, y: i16) -> u16 {
    sim().fb[y as usize * W + x as usize]
}

fn key(app: Entry, id: u8, kind: u8) {
    app(&API, AppEvent::Key { id, kind });
    app(&API, AppEvent::Draw);
}

/// In a title too, which is drawn a letter at a time.
fn said(what: &str) -> bool {
    texts().concat().contains(what)
}

/// The last text drawn that starts like this, without the start.
fn value(start: &str) -> Option<String> {
    texts().iter().rev().find_map(|t| t.strip_prefix(start)).map(|t| t.trim().to_string())
}

fn number(start: &str) -> u32 {
    value(start).and_then(|t| t.split(' ').next().unwrap().parse().ok()).unwrap_or(u32::MAX)
}

fn test_echo() {
    println!("ECHO");
    let app: Entry = echo::entry;
    start(app);
    shot("echo_1_open");
    let lit = || echo::PADS.iter().find(|p| px(p.1 + 3, p.2 + 3) == p.3).map(|p| p.0);
    // Watches the pads light up, and returns their keys.
    let watch = |want: usize| {
        let (mut keys, mut was) = (Vec::new(), None);
        for _ in 0..4000 {
            frames(app, 16);
            let now = lit();
            if now != was {
                keys.extend(now);
            }
            was = now;
            if keys.len() == want && now.is_none() {
                break;
            }
        }
        frames(app, 400);
        keys
    };
    sim().now += 12_345;
    tap(app, MENU);
    let mut last: Vec<u8> = Vec::new();
    let mut grows = true;
    let mut all = std::collections::HashSet::new();
    for round in 1..=20 {
        let keys = watch(round);
        grows &= keys.len() == round && keys[..round - 1] == last[..];
        if round == 5 {
            shot("echo_2_turn");
        }
        for &k in &keys {
            tap(app, k);
            frames(app, 32);
        }
        all.extend(keys.iter().copied());
        last = keys;
    }
    check(grows, "every round repeats the pattern with one more at the end");
    check(all.len() == 4, "all four pads are used");
    let keys = watch(21);
    tap(app, if keys[0] == 2 { 4 } else { 2 });
    shot("echo_3_over");
    check(any("20") && any("AGAIN"), &format!("a wrong pad ends it at 20: {:?}", texts().last()));
    after(app, MENU);
    check(watch(1).len() == 1, "MENU starts again with one");
    closes(app);
}

fn test_reaction() {
    println!("REACTION");
    let app: Entry = reaction::entry;
    start(app);
    shot("reaction_1_open");
    let green = || px(80, 30) == reaction::GO;
    let mut waits = Vec::new();
    let mut right = true;
    for (i, ms) in [180u32, 220, 260, 300, 340].into_iter().enumerate() {
        sim().now += random() % 9000;
        tap(app, MENU);
        let from = sim().now;
        while !green() && sim().now - from < 100_000 {
            frames(app, 16);
        }
        waits.push((sim().now - from) / 10);
        if i == 0 {
            shot("reaction_2_go");
        }
        sim().now += ms * 10;
        texts().clear();
        key(app, 5, PRESS);
        key(app, 5, RELEASE);
        right &= any(&format!("{ms}")) || any(&format!("{}", ms + 1));
        frames(app, 1000);
    }
    shot("reaction_3_five");
    check(right, "it shows the time from green to the key, to a thousandth");
    check(any("260") || any("261"), "after five tries it shows the average");
    check(waits.iter().all(|w| (1400..5200).contains(w)) && waits.iter().max().unwrap() - waits.iter().min().unwrap() > 200, &format!("green comes after a different wait each time: {waits:?}"));
    tap(app, MENU);
    frames(app, 300);
    after(app, 5);
    check(any("TOO SOON") && !green(), "a key before green is too soon");
    closes(app);
}

fn test_tic_tac_toe() {
    println!("TIC TAC TOE");
    // Every game there is against its best play, with either side first.
    fn all(me: u16, them: u16, my_turn: bool, seen: &mut [u32; 3]) {
        if tictac::won(them) {
            seen[0] += 1;
        } else if tictac::won(me) {
            seen[1] += 1;
        } else if me | them == 0o777 {
            seen[2] += 1;
        } else if my_turn {
            let i = tictac::best(me, them, random() as usize % 9);
            assert!((me | them) >> i & 1 == 0);
            all(me | 1 << i, them, false, seen);
        } else {
            (0..9).filter(|i| (me | them) >> i & 1 == 0).for_each(|i| all(me, them | 1 << i, true, seen));
        }
    }
    let mut seen = [0; 3];
    all(0, 0, true, &mut seen);
    all(0, 0, false, &mut seen);
    check(seen[0] == 0 && seen[1] > 100, &format!("its best play never loses: lost {}, won {}, drew {}", seen[0], seen[1], seen[2]));
    let app: Entry = tictac::entry;
    start(app);
    shot("tictac_1_open");
    let tally = || (number("YOU "), number("RADIO "), number("DRAWN "));
    let mut play = |games: u32, name: &str| {
        let mut ended = 0;
        for g in 0..games {
            for _ in 0..200 {
                sim().now += random() % 5000;
                texts().clear();
                tap(app, 1 + (random() % 9) as u8);
                frames(app, 600);
                if any("AGAIN") {
                    ended += 1;
                    break;
                }
            }
            if g == 3 {
                shot(&format!("tictac_2_{name}"));
            }
            tap(app, MENU);
            frames(app, 600);
        }
        ended
    };
    let done = play(60, "easy");
    let (you, radio, drawn) = tally();
    check(done == 60 && you + radio + drawn == 60, &format!("60 games on EASY all end and are counted: {you} {radio} {drawn}"));
    check(you >= 5, "random keys sometimes win on EASY");
    after(app, STAR);
    check(said("HARD"), "* makes it hard");
    texts().clear();
    let done = play(40, "hard");
    let (you, ..) = tally();
    check(done == 40 && you == 0, &format!("nobody wins on HARD ({you})"));
    closes(app);
}

/// The lights in SWITCHES, off the screen.
fn lights() -> u32 {
    let on = app_theme::pal().accent;
    (0..25).filter(|i| px(switches::X + i % 5 * switches::CELL + 9, switches::Y + i / 5 * switches::CELL + 4) == on).fold(0, |b, i| b | 1 << i)
}

fn test_switches() {
    println!("SWITCHES");
    let app: Entry = switches::entry;
    check(switches::press(0, 12) == 1 << 7 | 1 << 11 | 1 << 12 | 1 << 13 | 1 << 17, "a switch flips itself and its four neighbors");
    check(switches::press(0, 0) == 0b100011 && switches::press(0, 24) == 1 << 19 | 1 << 23 | 1 << 24 && switches::press(0, 4) == 1 << 3 | 1 << 4 | 1 << 9, "and not round the edge");
    // Solves a board by trying the first row and chasing the lights down.
    let solve = |board: u32| {
        (0u32..32).filter_map(|top| {
            let (mut b, mut keys) = (board, Vec::new());
            for i in 0..25 {
                if if i < 5 { top >> i & 1 != 0 } else { b >> (i - 5) & 1 != 0 } {
                    b = switches::press(b, i);
                    keys.push(i);
                }
            }
            (b == 0).then_some(keys)
        }).min_by_key(|k| k.len())
    };
    start(app);
    shot("switches_1_open");
    let (mut ok, mut at) = (true, 12i16);
    let mut lengths = Vec::new();
    for level in 1..=20 {
        let board = lights();
        let Some(keys) = solve(board) else {
            ok = false;
            break;
        };
        lengths.push(keys.len());
        ok &= board != 0;
        if level == 6 {
            shot("switches_2_level6");
        }
        for want in keys {
            let want = want as i16;
            while at / 5 != want / 5 {
                let down = want / 5 > at / 5;
                tap(app, if down { 8 } else { 2 });
                at += if down { 5 } else { -5 };
            }
            while at != want {
                tap(app, if want > at { 6 } else { 4 });
                at += (want - at).signum();
            }
            texts().clear();
            tap(app, 5);
        }
        ok &= lights() == 0 && any("SOLVED");
        tap(app, MENU);
    }
    check(ok, "20 levels, each can be solved, and it says so");
    check(lengths[0] <= 3 && lengths.iter().skip(8).any(|&l| l >= 6), &format!("they get harder: {lengths:?} presses"));
    let board = lights();
    tap(app, 5);
    tap(app, STAR);
    check(lights() == board, "* starts the level again");
    closes(app);
}

fn test_maze() {
    println!("MAZE");
    // Every cell can be reached in one way only.
    let mut ok = true;
    let mut rng = game_kit::Rng::new();
    for (w, h) in [(13usize, 9usize), (17, 12), (26, 18)] {
        for _ in 0..50 {
            let mut cells = vec![0u8; w * h];
            maze::carve(&mut rng, &mut cells, w);
            let doors: usize = cells.iter().map(|c| (c & 1) as usize + (c >> 1 & 1) as usize).sum();
            ok &= doors == w * h - 1 && maze_path(&cells, w).1 == w * h;
        }
    }
    check(ok, "150 mazes: one way, and only one, to every cell");
    let app: Entry = maze::entry;
    start(app);
    shot("maze_1_open");
    let mut done = 0;
    for level in 0..6 {
        let (cells, w) = maze::now();
        let path = maze_path(cells, w).0;
        for (i, k) in path.iter().enumerate() {
            if level == 3 && i == path.len() / 2 {
                shot("maze_2_middle");
            }
            texts().clear();
            tap(app, *k);
        }
        done += u32::from(any("MENU"));
        if level == 3 {
            shot("maze_3_done");
        }
        tap(app, MENU);
    }
    check(done == 6, "the way through ends each of six levels");
    // Walls hold: random keys never go through one.
    let mut held = true;
    for _ in 0..3000 {
        let (cells, w) = maze::now();
        let at = maze::place();
        let k = [2u8, 4, 6, 8][random() as usize % 4];
        let open = match k {
            2 => at >= w && cells[at - w] & 2 != 0,
            8 => cells[at] & 2 != 0,
            4 => at % w > 0 && cells[at - 1] & 1 != 0,
            _ => cells[at] & 1 != 0,
        };
        tap(app, k);
        held &= (maze::place() != at) == open;
    }
    check(held, "walls stop you, and doors don't");
    // A held key keeps going, until it's let go.
    let mut far = 0;
    for _ in 0..200 {
        let k = [2u8, 4, 6, 8][random() as usize % 4];
        let from = maze::place();
        key(app, k, PRESS);
        frames(app, 1500);
        let to = maze::place();
        let w = maze::now().1;
        far = far.max(if from / w == to / w { from.abs_diff(to) } else { from.abs_diff(to) / w });
        key(app, k, RELEASE);
        frames(app, 1500);
        held &= maze::place() == to;
    }
    check(held && far >= 3, &format!("a held key walks on, up to {far} cells here, and stops when it's let go"));
    closes(app);
}

/// The keys from the first cell to the last, and how many cells can be reached.
fn maze_path(cells: &[u8], w: usize) -> (Vec<u8>, usize) {
    let mut from = vec![None; cells.len()];
    from[0] = Some((0, 0u8));
    let mut queue = std::collections::VecDeque::from([0usize]);
    while let Some(at) = queue.pop_front() {
        let mut ways = Vec::new();
        if cells[at] & 1 != 0 { ways.push((at + 1, 6u8)); }
        if cells[at] & 2 != 0 { ways.push((at + w, 8)); }
        if at % w > 0 && cells[at - 1] & 1 != 0 { ways.push((at - 1, 4)); }
        if at >= w && cells[at - w] & 2 != 0 { ways.push((at - w, 2)); }
        for (to, k) in ways {
            if to < cells.len() && from[to].is_none() {
                from[to] = Some((at, k));
                queue.push_back(to);
            }
        }
    }
    let (mut at, mut keys) = (cells.len() - 1, Vec::new());
    while at != 0 {
        let Some((f, k)) = from[at] else { break };
        keys.push(k);
        at = f;
    }
    keys.reverse();
    (keys, from.iter().flatten().count())
}

fn test_life() {
    println!("LIFE");
    let (w, h) = (life::COLS, life::ROWS);
    let slow = |g: &life::Grid| {
        let mut out = [0u64; life::ROWS];
        for y in 0..h {
            for x in 0..w {
                let n = (0..9).filter(|&k| k != 4).filter(|k| g[(y + h + k / 3 - 1) % h] >> ((x + w + k % 3 - 1) % w) & 1 != 0).count();
                if n == 3 || n == 2 && g[y] >> x & 1 != 0 {
                    out[y] |= 1 << x;
                }
            }
        }
        out
    };
    let mut ok = true;
    for density in 0..40 {
        let mut g = [0u64; life::ROWS];
        for y in 0..h {
            for x in 0..w {
                g[y] |= u64::from(random() % 40 < density) << x;
            }
        }
        for _ in 0..25 {
            let next = life::step(&g);
            ok &= next == slow(&g);
            g = next;
        }
    }
    check(ok, "1000 generations are what the rules say, edges included");
    let run = |i: usize, n: usize| (0..n).fold(life::pattern(i), |g, _| life::step(&g));
    let alive = |g: &life::Grid| g.iter().map(|r| r.count_ones()).sum::<u32>();
    let moved = |g: &life::Grid, dx: usize, dy: usize| {
        let mut out = [0u64; life::ROWS];
        for y in 0..h { for x in 0..w { out[(y + dy) % h] |= (g[y] >> x & 1) << ((x + dx) % w); } }
        out
    };
    check(run(0, 4) == moved(&life::pattern(0), 1, 1), "the glider moves by one in four generations");
    check((0..w).any(|dx| dx != 0 && run(1, 4) == moved(&life::pattern(1), dx, 0)), "the spaceship flies");
    check(run(2, 3) == life::pattern(2) && run(2, 1) != life::pattern(2), "the pulsar takes three generations");
    check(alive(&life::pattern(3)) == 5 && alive(&life::pattern(4)) == 7, "the R-pentomino has 5 cells and the acorn 7");
    check(alive(&life::pattern(5)) == 36 && alive(&run(5, 30)) == 41, &format!("the gun has 36, and fires a glider in 30 generations ({})", alive(&run(5, 30))));
    let app: Entry = life::entry;
    start(app);
    frames(app, 3000);
    shot("life_1_random");
    let names = ["GLIDER", "SPACESHIP", "PULSAR", "R-PENTOMINO", "ACORN", "GLIDER GUN"];
    let mut ok = true;
    for (i, name) in names.iter().enumerate() {
        after(app, i as u8 + 1);
        ok &= said(name);
        frames(app, 2500);
        shot(&format!("life_2_{}", i + 1));
    }
    check(ok, "1 to 6 are the patterns, by name");
    // The screen shows the same as the grid, after all those changes.
    let on = |x: usize, y: usize| px(x as i16 * 4 + 1, life::TOP + y as i16 * 4 + 1) != app_theme::pal().bg;
    let same = |g: &life::Grid| (0..h).all(|y| (0..w).all(|x| on(x, y) == (g[y] >> x & 1 != 0)));
    check(same(life::now()), "the screen shows the grid");
    tap(app, MENU);
    let still = *life::now();
    frames(app, 2000);
    check(*life::now() == still, "MENU stops it");
    tap(app, POUND);
    check(*life::now() == life::step(&still) && same(life::now()), "# goes one generation");
    tap(app, MENU);
    frames(app, 1000);
    check(*life::now() != still, "MENU goes on");
    closes(app);
}

fn test_secret_word() {
    println!("SECRET WORD");
    let words: Vec<&str> = std::str::from_utf8(secretword::WORDS).unwrap().split(' ').collect();
    let unique: std::collections::HashSet<_> = words.iter().collect();
    check(words.len() >= 60 && unique.len() == words.len(), &format!("{} words, each once", words.len()));
    check(words.iter().all(|w| (4..=11).contains(&w.len()) && w.bytes().all(|b| b.is_ascii_uppercase())), "they fit the line, letters only");
    let app: Entry = secretword::entry;
    start(app);
    shot("word_1_open");
    let guess = |letter: u8| {
        let mut at = secretword::cursor() as i32;
        let want = (letter - b'A') as i32;
        while at != want {
            if at / 13 != want / 13 {
                tap(app, if want > at { 8 } else { 2 });
                at += if want > at { 13 } else { -13 };
            } else {
                tap(app, if want > at { 6 } else { 4 });
                at += (want - at).signum();
            }
        }
        texts().clear();
        tap(app, 5);
    };
    let mut seen = std::collections::HashSet::new();
    let (mut won, mut lost) = (0, 0);
    for round in 0..40 {
        sim().now += random() % 9000;
        let word = secretword::word().to_vec();
        seen.insert(word.clone());
        let mut left: Vec<u8> = (b'A'..=b'Z').collect();
        if round % 2 == 0 {
            left.retain(|c| word.contains(c));
        } else {
            left.retain(|c| !word.contains(c));
        }
        for (i, c) in left.into_iter().enumerate() {
            guess(c);
            if round < 2 && i == 3 {
                shot(&format!("word_2_{round}"));
            }
            if any("MENU NEXT") {
                break;
            }
        }
        won += u32::from(any("RIGHT"));
        lost += u32::from(any("IT WAS") || any("LOST"));
        if round < 2 {
            shot(&format!("word_3_end{round}"));
        }
        tap(app, MENU);
    }
    check(won == 20 && lost == 20, &format!("the right letters win and the wrong ones lose: {won} and {lost}"));
    check(seen.len() > 20, &format!("{} different words in 40 rounds", seen.len()));
    closes(app);
}

fn test_lander() {
    println!("LANDER");
    let app: Entry = lander::entry;
    start(app);
    shot("lander_1_open");
    tap(app, MENU);
    texts().clear();
    frames(app, 9000);
    check(any("CRASHED"), "with the engine off it crashes");
    shot("lander_2_crash");
    // Flies it with one key at a time, as the keypad allows.
    let mut landed = 0;
    for level in 0..8 {
        tap(app, MENU);
        texts().clear();
        let mut down = None;
        for step in 0..6000 {
            let (x, y, vx, vy, pad, ground) = lander::flight();
            let off = pad - x;
            let want_vx = (off * 6).clamp(-150, 150);
            let height = ground - y;
            let want_vy = if off.abs() > 12 && height < 40 { -40 } else { (height * 5).clamp(50, 260) };
            let k = if vy > want_vy { Some(5) } else if vx < want_vx - 25 { Some(6) } else if vx > want_vx + 25 { Some(4) } else { None };
            if k != down {
                if let Some(d) = down { key(app, d, RELEASE); }
                if let Some(k) = k { key(app, k, PRESS); }
                down = k;
            }
            frames(app, 16);
            if level == 1 && step == 70 {
                shot("lander_3_flying");
            }
            if any("LANDED") || any("CRASHED") {
                break;
            }
        }
        if let Some(d) = down { key(app, d, RELEASE); }
        landed += u32::from(any("LANDED"));
        if level == 1 {
            shot("lander_4_landed");
        }
    }
    check(landed >= 7, &format!("a careful pilot lands {landed} of 8, so every level can be done"));
    closes(app);
}

fn test_blackjack() {
    println!("BLACKJACK");
    // Cards are 0 to 51: 0 is an ace, 1 a two, 9 to 12 are tens.
    for (cards, want) in [(&[0u8, 12][..], (21, true)), (&[0, 13], (12, true)), (&[0, 13, 26, 39], (14, true)), (&[0, 5, 9], (17, false)), (&[9, 10, 11], (30, false)),
        (&[4, 5], (11, false)), (&[0, 7, 1], (21, true)), (&[0, 9, 9], (21, false)), (&[], (0, false))] {
        check(blackjack::total(cards) == want, &format!("{cards:?} is {want:?}: {:?}", blackjack::total(cards)));
    }
    let app: Entry = blackjack::entry;
    start(app);
    shot("jack_1_bet");
    let mut chips = blackjack::table().3;
    check(chips == 100 && said("CHIPS 100"), "you start with 100 chips");
    let (mut fair, mut dealer, mut counted, mut twice) = (true, true, true, false);
    let mut ends = std::collections::HashMap::new();
    let mut won = 0i64;
    for hand in 0..3000 {
        sim().now += random() % 5000;
        tap(app, MENU);
        let mut stake = 10;
        for _ in 0..14 {
            if blackjack::table().2 {
                break;
            }
            let (you, their, ..) = blackjack::table();
            let (sum, soft) = blackjack::total(you);
            let up = blackjack::total(&their[..1]).0;
            let hit = if soft { sum < 18 } else { sum < 12 || sum < 17 && up > 6 };
            if you.len() == 2 && sum == 11 && chips >= 20 {
                stake = 20;
                tap(app, 3);
            } else {
                tap(app, if hit { 1 } else { 2 });
            }
            if hand == 4 { shot("jack_2_play"); }
            for _ in 0..12 {
                frames(app, 600);
            }
        }
        let (you, their, over, _) = blackjack::table();
        fair &= over;
        let mut cards: Vec<u8> = you.iter().chain(their).copied().collect();
        cards.sort();
        let n = cards.len();
        cards.dedup();
        twice |= cards.len() != n;
        let ((a, _), (b, _)) = (blackjack::total(you), blackjack::total(their));
        let jack = |c: &[u8]| c.len() == 2 && blackjack::total(c).0 == 21;
        let gain: i32 = if jack(you) && jack(their) { 0 } else if jack(you) { 15 } else if jack(their) || a > 21 { -stake } else if b > 21 || a > b { stake } else if a == b { 0 } else { -stake };
        dealer &= a > 21 || jack(you) || b >= 17;
        dealer &= their.len() < 3 || blackjack::total(&their[..their.len() - 1]).0 < 17;
        let now = blackjack::table().3;
        counted &= now as i32 == chips as i32 + gain;
        won += gain as i64;
        *ends.entry(gain.signum()).or_insert(0) += 1;
        chips = now;
        if hand < 6 { shot(&format!("jack_3_end{hand}")); }
        if chips < 10 {
            tap(app, MENU);
            chips = blackjack::table().3;
            counted &= chips == 100;
        }
    }
    check(fair, "every hand comes to an end");
    check(!twice, "no card is dealt twice in a hand");
    check(dealer, "the dealer draws to 17 and then stands");
    check(counted, "the chips are right after 3000 hands, and none left means a new 100");
    let per = won as f64 / 3000.0 / 10.0;
    check(per.abs() < 0.12, &format!("the odds are a normal table's: {:+.1}% a hand, {ends:?}", per * 100.0));
    closes(app);
}

fn test_show() {
    println!("SHOW");
    let app: Entry = show::entry;
    start(app);
    check(unsafe { LIGHT_HELD }, "it keeps the light on");
    let mut moving = true;
    for (i, name) in ["STARS", "RAIN", "BOUNCE", "PLASMA", "FIREWORKS"].iter().enumerate() {
        after(app, i as u8 + 1);
        check(any(name), &format!("{} is {name}", i + 1));
        frames(app, 4000);
        if i == 4 {
            // A rocket that has burst.
            let lit = || sim().fb.iter().filter(|&&c| c != 0).count();
            (0..900).any(|_| { frames(app, 16); lit() > 90 });
        }
        shot(&format!("show_{}", i + 1));
        for _ in 0..20 {
            let was = sim().fb.clone();
            frames(app, 1500);
            moving &= was != sim().fb;
        }
        check(sim().fb.iter().any(|&c| c != sim().fb[0]), &format!("{name} shows something"));
    }
    check(moving, "they keep moving");
    after(app, DOWN);
    check(any("STARS"), "the arrows go round");
    closes(app);
}

/// Types a number, after rubbing out the last one.
fn enter(app: Entry, n: &str) {
    for _ in 0..8 {
        tap(app, POUND);
    }
    texts().clear();
    for c in n.bytes() {
        tap(app, if c.is_ascii_digit() { c - b'0' } else { STAR });
    }
}

fn test_units() {
    println!("UNITS");
    let app: Entry = units::entry;
    start(app);
    shot("units_1_open");
    // Exact definitions: a mile is 1.609344 km, a pound 0.45359237 kg, a US gallon 3.785411784 l.
    let k: [(&str, &str, f64, f64); 8] = [("MILES", "KM", 1.609344, 0.0), ("FEET", "METERS", 0.3048, 0.0), ("INCHES", "CM", 2.54, 0.0), ("DEG F", "DEG C", 5.0 / 9.0, -32.0),
        ("POUNDS", "KG", 0.45359237, 0.0), ("GALLONS", "LITERS", 3.785411784, 0.0), ("PSI", "KPA", 6.894757293, 0.0), ("ACRES", "HECTARES", 0.40468564224, 0.0)];
    for (from, to, by, add) in k {
        texts().clear();
        let mut ok = true;
        let mut worst = String::new();
        for back in [false, true] {
            for n in ["1", "7", "100", "2.5", "98.6", "12345", "99999.9", "0", "0.1"] {
                let n = if by == 5.0 / 9.0 { &n.replace('.', "") } else { n };
                // Five digits at most before the point.
                if n.split('.').next().unwrap().len() > 5 || n.starts_with('0') && n.len() > 1 && !n.contains('.') { continue; }
                enter(app, n);
                let v: f64 = n.parse().unwrap();
                let want = if back { v / by - add } else { (v + add) * by };
                let got = texts().iter().rev().find_map(|t| t.parse::<f64>().ok());
                let close = got.is_some_and(|g| (g - want).abs() <= 0.0051 + want.abs() * 2e-6);
                if !close { worst = format!("{n} back {back}: {got:?} not {want:.2}"); }
                ok &= close;
            }
            if from == "DEG F" && !back { shot("units_2_heat"); }
            texts().clear();
            tap(app, MENU);
        }
        check(ok && any(from) && any(to), &format!("{from} and {to}, both ways {worst}"));
        tap(app, DOWN);
    }
    for _ in 0..3 { tap(app, DOWN); }
    enter(app, "40");
    after(app, STAR);
    check(any("-40") && texts().iter().filter(|t| t.contains("-40")).count() >= 2, "* makes degrees negative: -40 F is -40 C");
    tap(app, UP);
    closes(app);
}

fn test_coax() {
    println!("COAX");
    // dB for 100 feet at 50, 146 and 440 MHz, from Universal Radio's table (LMR-600: Santa Clara County ARES).
    let table = [("RG-58", [4.1, 6.1, 10.4]), ("RG-8X", [2.1, 4.5, 8.1]), ("LMR-200", [2.3, 3.9, 6.9]), ("LMR-240", [1.7, 3.0, 5.2]),
        ("RG-213", [1.5, 2.8, 5.1]), ("LMR-400", [0.9, 1.5, 2.7]), ("LMR-600", [0.5, 1.0, 1.7])];
    let app: Entry = coax::entry;
    start(app);
    shot("coax_1_open");
    for (name, loss) in table {
        let mut ok = true;
        let mut why = String::new();
        for db in loss {
            for ft in [0u32, 10, 25, 100, 333, 999] {
                enter(app, &ft.to_string());
                let want = db * ft as f64 / 100.0;
                let got: f64 = value("LOSS ").and_then(|t| t.trim_end_matches(" DB").parse().ok()).unwrap_or(-1.0);
                let part: f64 = texts().iter().rev().find_map(|t| t.strip_suffix("%").and_then(|t| t.trim().parse().ok())).unwrap_or(-1.0);
                let share = 100.0 * 10f64.powf(-want / 10.0);
                let near = (got - want).abs() < 0.051 && (part - share).abs() < 0.61;
                if !near { why = format!("{ft} ft: {got} dB {part}% not {want:.2} {share:.1}"); }
                ok &= near;
            }
            tap(app, MENU);
        }
        texts().clear();
        app(&API, AppEvent::Enter);
        app(&API, AppEvent::Draw);
        check(ok, &format!("{name} at three bands and six lengths {why}"));
        for _ in 0..table.iter().position(|t| t.0 == name).unwrap() + 1 { tap(app, DOWN); }
        if name != "LMR-600" { check(any(table[table.iter().position(|t| t.0 == name).unwrap() + 1].0), "the next cable is there"); }
    }
    enter(app, "50");
    shot("coax_2_50ft");
    closes(app);
}
