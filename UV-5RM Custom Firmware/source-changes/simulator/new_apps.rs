//! Tests for the game packs ARCADE 2, BOARD GAMES and BRAIN GAMES, and for TOOLBOX,
//! ACTIVITY LOG and MORSE.

use super::*;

const PRESS: u8 = 0;
const RELEASE: u8 = 1;
const SINGLE: u8 = 2;
const STAR: u8 = 10;
const POUND: u8 = 11;
const MENU: u8 = 12;
const EXIT: u8 = 13;
const UP: u8 = 14;
const DOWN: u8 = 15;

pub fn test() {
    test_board_rules();
    test_games();
    test_opponents();
    test_solitaire();
    test_sudoku();
    test_code();
    test_timers();
    test_calculator();
    test_band_guide();
    test_activity_log();
    test_practice();
    test_beacon();
}

/// A key press as the radio sends it. True if the app leaves for its package's menu.
pub fn tap(app: Entry, id: u8) -> bool {
    let mut left = false;
    for kind in [PRESS, SINGLE, RELEASE] {
        left |= matches!(app(&API, AppEvent::Key { id, kind }), AppResult::Chain(0));
        if left {
            return true;
        }
    }
    app(&API, AppEvent::Draw);
    false
}

pub fn frames(app: Entry, ms: u32) {
    let end = sim().now.wrapping_add(ms * 10);
    let mut last = sim().now;
    while (end.wrapping_sub(sim().now) as i32) > 0 {
        sim().now = sim().now.wrapping_add(160);
        let dt = sim().now.wrapping_sub(last);
        last = sim().now;
        app(&API, AppEvent::Tick { dt_100us: dt });
        app(&API, AppEvent::Draw);
    }
}

pub fn open(app: Entry) {
    app(&API, AppEvent::Enter);
    app(&API, AppEvent::Draw);
}

/// A package header, so the app finds its place to save.
fn install(name: &str) {
    nor_clear();
    let slot = 0x14_C000 + 3 * 0x8000;
    nor()[slot..slot + 108].fill(0);
    nor()[slot..slot + 4].copy_from_slice(b"OVL1");
    nor()[slot + 8] = 1;
    nor()[slot + 12..slot + 12 + name.len()].copy_from_slice(name.as_bytes());
}

pub fn saw(what: &str) -> bool {
    texts().iter().any(|t| t == what)
}

/// The number at the end of a line like "SCORE 120".
fn number(label: &str) -> Option<u32> {
    let found = texts().iter().rev().find(|t| t.starts_with(label))?;
    found[label.len()..].trim().trim_end_matches(" S").parse().ok()
}

pub fn random() -> u32 {
    static mut X: u32 = 0x2545_F491;
    unsafe {
        X ^= X << 13;
        X ^= X >> 17;
        X ^= X << 5;
        X >> 4
    }
}

// ---- the rules, against counts published for each game ----

fn reversi_count(me: u64, them: u64, depth: u8, passed: bool) -> u64 {
    if depth == 0 {
        return 1;
    }
    let mut left = reversi::moves(me, them);
    if left == 0 {
        return if passed { 1 } else { reversi_count(them, me, depth - 1, true) };
    }
    let mut n = 0;
    while left != 0 {
        let at = left & left.wrapping_neg();
        left &= !at;
        let turned = reversi::flips(me, them, at);
        assert!(turned != 0);
        n += reversi_count(them & !turned, me | turned | at, depth - 1, false);
    }
    n
}

fn checkers_count(p: &checkers::Pos, depth: u8) -> u64 {
    if depth == 0 {
        return 1;
    }
    let jumps = p.must_jump();
    (0..128)
        .filter_map(|i| p.nth(i, jumps))
        .map(|m| {
            let q = p.make(m);
            // A jump that goes on is one move, not two.
            checkers_count(&q, if q.turn == p.turn { depth } else { depth - 1 })
        })
        .sum()
}

fn test_board_rules() {
    println!("BOARD GAMES: the rules");
    let start = (1u64 << 28 | 1 << 35, 1u64 << 27 | 1 << 36);
    let counts: Vec<u64> = (1..=7).map(|d| reversi_count(start.0, start.1, d, false)).collect();
    check(counts == [4, 12, 56, 244, 1396, 8200, 55092], &format!("Reversi has the known number of games {counts:?}"));
    let start = checkers::Pos { side: [0xFFF0_0000, 0x0000_0FFF], kings: 0, turn: 0, chain: 32 };
    let counts: Vec<u64> = (1..=8).map(|d| checkers_count(&start, d)).collect();
    check(
        counts == [7, 49, 302, 1469, 7361, 36768, 179740, 845931],
        &format!("Checkers has the known number of games {counts:?}"),
    );

    // Four in a row: random games, with every line looked for the slow way.
    let slow = |cells: &[[u8; 6]; 7], who: u8| {
        let at = |c: i32, r: i32| (0..7).contains(&c) && (0..6).contains(&r) && cells[c as usize][r as usize] == who;
        (0..7).any(|c| {
            (0..6).any(|r| [(1, 0), (0, 1), (1, 1), (1, -1)].iter().any(|(dc, dr)| (0..4).all(|k| at(c + dc * k, r + dr * k))))
        })
    };
    let mut same = true;
    let mut wins = 0;
    for _ in 0..3000 {
        let mut cells = [[0u8; 6]; 7];
        let mut side = [0u64; 2];
        for turn in 0..42 {
            let who = turn % 2;
            let mut col = random() as usize % 7;
            while fourrow::landing(side[0] | side[1], col) == 0 {
                col = (col + 1) % 7;
            }
            // Every square said to win has to, and no other.
            let hot = fourrow::threats(side[who], side[0] | side[1]);
            let to = fourrow::landing(side[0] | side[1], col);
            let row = to.trailing_zeros() as usize - col * 7;
            cells[col][row] = who as u8 + 1;
            side[who] |= to;
            let won = slow(&cells, who as u8 + 1);
            same &= won == (hot & to != 0) && won == (fourrow::lines(side[who]) != 0);
            if won {
                wins += 1;
                break;
            }
        }
    }
    check(same && wins > 2000, &format!("Four in a Row finds every line of four ({wins} games)"));
}

// ---- playing them ----

fn test_games() {
    let games: [(&str, &str, Entry, &[u8]); 5] = [
        ("breakout", "ARCADE 2", breakout::entry, &[4, 6, 5]),
        ("invaders", "ARCADE 2", invaders::entry, &[4, 6]),
        ("hopper", "ARCADE 2", hopper::entry, &[2, 2, 2, 4, 6, 8]),
        ("fourrow", "BOARD GAMES", fourrow::entry, &[1, 2, 3, 4, 5, 6, 7, UP, 0]),
        ("reversi", "BOARD GAMES", reversi::entry, &[2, 4, 6, 8, 5, 5]),
    ];
    for (name, pack, app, keys) in games {
        println!("{pack}: {name}");
        reset(146_520_000);
        install(pack);
        open(app);
        shot(&format!("{name}_1_ready"));
        tap(app, 5);
        frames(app, 600);
        shot(&format!("{name}_2_start"));
        tap(app, MENU);
        shot(&format!("{name}_3_paused"));
        check(texts().iter().any(|t| t == "PAUSED"), "MENU pauses it");
        tap(app, 5);
        // Random keys until a game ends, several times over.
        let (mut ended, mut scored) = (0, 0);
        let mut halfway = false;
        for step in 0..60_000 {
            texts().clear();
            let id = keys[random() as usize % keys.len()];
            app(&API, AppEvent::Key { id, kind: PRESS });
            frames(app, 40 + random() % 250);
            app(&API, AppEvent::Key { id, kind: RELEASE });
            frames(app, 20);
            if step == 60 && !halfway {
                halfway = true;
                shot(&format!("{name}_4_playing"));
            }
            if saw("5 PLAY AGAIN") {
                ended += 1;
                scored += (number("SCORE ").unwrap_or(0) > 0) as u32;
                if ended == 1 {
                    shot(&format!("{name}_5_over"));
                }
                if ended == 5 {
                    break;
                }
                tap(app, 5);
            }
        }
        check(ended == 5, &format!("plays to the end every time ({ended} games, {scored} scored)"));
        if pack == "ARCADE 2" {
            check(scored > 0, "keeps score");
            check(nor()[0x14_C000 + 3 * 0x8000 + 0x7000] == 0xA5, "saves the best score");
        }
        check(tap(app, EXIT), "EXIT goes back to the menu");
        check(sim().ptt_calls == 0 && sim().tx_enable_calls == 0, "never enables TX");
    }
}

/// The best of some moves by the game's own search, looking further ahead than EASY does.
fn best<M: Copy>(moves: &[M], value: impl Fn(M) -> i16) -> Option<M> {
    // None once the game is over and its last position is showing.
    moves.iter().copied().max_by_key(|&m| (value(m), random() % 100))
}

fn four_player(app: Entry) {
    let ([me, them], _) = fourrow::position();
    let taken = me | them;
    let open: Vec<usize> = (0..7).filter(|&c| fourrow::landing(taken, c) != 0).collect();
    let Some(c) = best(&open, |c| {
        let to = fourrow::landing(taken, c);
        if fourrow::threats(me, taken) & to != 0 { 9000 } else { -fourrow::search(them, me | to, 6, -5000, 5000) }
    }) else { return };
    tap(app, c as u8 + 1);
}

fn reversi_player(app: Entry) {
    let ([me, them], _) = reversi::position();
    let moves = reversi::moves(me, them);
    let all: Vec<u32> = (0..64).filter(|i| moves >> i & 1 != 0).collect();
    let Some(i) = best(&all, |i| {
        let turned = reversi::flips(me, them, 1 << i);
        -reversi::search(them & !turned, me | turned | 1 << i, 4, -20_000, 20_000, false)
    }) else { return };
    // Along to the square from wherever the cursor is.
    let at = |s: &[u16]| (0..64u32).find(|&i| s[(15 + i as usize / 8 * 14) * W + 2 + i as usize % 8 * 14] == app_theme::pal().text).unwrap();
    while at(&sim().fb) % 8 != i % 8 {
        tap(app, 6);
    }
    while at(&sim().fb) / 8 != i / 8 {
        tap(app, 8);
    }
    tap(app, 5);
}

fn checkers_go(app: Entry, to: u8) {
    // Counted, because a finished game doesn't move its cursor any more.
    for _ in 0..(to % 4 + 4 - checkers::position().1 % 4) % 4 {
        tap(app, 6);
    }
    for _ in 0..(to / 4 + 8 - checkers::position().1 / 4) % 8 {
        tap(app, DOWN);
    }
    tap(app, 5);
}

fn checkers_player(app: Entry) {
    let (p, _) = checkers::position();
    let jumps = p.must_jump();
    let all: Vec<checkers::Move> = (0..128).filter_map(|i| p.nth(i, jumps)).collect();
    let Some(m) = best(&all, |m| {
        let q = p.make(m);
        unsafe { checkers::NODES = 0 };
        if q.turn == p.turn { checkers::search(&q, 4, -16_000, 16_000) } else { -checkers::search(&q, 3, -16_000, 16_000) }
    }) else { return };
    if p.chain == 32 {
        checkers_go(app, m.from);
    }
    checkers_go(app, m.to);
}

/// Whole games at each level by a player that thinks ahead.
fn test_opponents() {
    let games: [(&str, Entry, fn(Entry), fn() -> bool, *mut u32, u32); 3] = [
        ("Four in a Row", fourrow::entry, four_player, || fourrow::position().1, &raw mut fourrow::NODES, 100_000),
        ("Reversi", reversi::entry, reversi_player, || reversi::position().1, &raw mut reversi::NODES, 30_000),
        ("Checkers", checkers::entry, checkers_player, || checkers::position().0.turn == 0, &raw mut checkers::NODES, 40_000),
    ];
    for (name, app, player, my_turn, nodes, limit) in games {
        for (level, title) in ["EASY", "NORMAL", "HARD"].iter().enumerate() {
            reset(146_520_000);
            sim().now += random() % 100_000;
            install("BOARD GAMES");
            open(app);
            for _ in 0..(level + 2) % 3 {
                tap(app, 6);
            }
            let (mut won, mut lost, mut drawn, mut wrong, mut best) = (0, 0, 0, 0, 0);
            let mut most = 0;
            for game in 0..10 {
                tap(app, 5);
                texts().clear();
                let mut turns = 0;
                while !saw("5 PLAY AGAIN") {
                    if my_turn() && !["YOU WIN!", "RADIO WINS", "A DRAW"].iter().any(|t| saw(t)) {
                        player(app);
                    }
                    unsafe { *nodes = 0 };
                    frames(app, 100);
                    most = most.max(unsafe { *nodes });
                    if turns == 90 && game == 0 {
                        shot(&format!("{}_{title}", name.replace(' ', "_")));
                    }
                    turns += 1;
                    assert!(turns < 20_000, "{name} never ends");
                }
                let score = number("SCORE ");
                won += saw("YOU WIN!") as u32;
                lost += saw("RADIO WINS") as u32;
                drawn += saw("A DRAW") as u32;
                wrong += (saw("YOU WIN!") != score.is_some_and(|s| s as usize / 100 == level + 1)) as u32;
                best = best.max(score.unwrap_or(0));
            }
            let saved = u32::from_le_bytes(
                (0..32).map(|i| 0x14_C000 + 3 * 0x8000 + 0x7000 + i * 8).take_while(|&a| nor()[a] == 0xA5).last()
                    .map_or([0; 4], |a| nor()[a + 4..a + 8].try_into().unwrap()),
            );
            check(
                won + lost + drawn == 10 && wrong == 0 && saved == best,
                &format!("{name} on {title}: {won} won, {lost} lost, {drawn} drawn, best {best}"),
            );
            check(most <= limit, &format!("thinks for at most {most} positions"));
        }
    }
}

fn test_solitaire() {
    println!("BRAIN GAMES: Solitaire");
    let app: Entry = solitaire::entry;
    reset(146_520_000);
    install("BRAIN GAMES");
    open(app);
    shot("solitaire_1_ready");
    tap(app, 5);
    shot("solitaire_2_dealt");
    // A simple player: each pile twice, sending up what it can, then the next card. Some
    // deals can't be won, so it starts over after a while.
    let mut won = 0;
    let mut deals = 1;
    'deal: for _ in 0..400 {
        for round in 0..200 {
            texts().clear();
            for id in [8, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 9, 9] {
                tap(app, id);
            }
            if round == 20 && deals == 1 {
                shot("solitaire_3_playing");
            }
            frames(app, 16);
            tap(app, 0);
            if round == 30 {
                frames(app, 2000);
            }
            if texts().iter().any(|t| t == "YOU WIN!") || {
                texts().clear();
                frames(app, 1600);
                saw("YOU WIN!")
            } {
                won += 1;
                shot("solitaire_4_won");
                break 'deal;
            }
        }
        deals += 1;
        tap(app, EXIT);
        open(app);
        tap(app, 5);
    }
    check(won == 1, &format!("can be won ({deals} deals)"));
    check(tap(app, EXIT), "EXIT goes back to the menu");
}

/// Reads the sudoku on screen: the digits drawn while the board is drawn afresh.
fn test_sudoku() {
    println!("BRAIN GAMES: Sudoku");
    let app: Entry = sudoku::entry;
    for (level, name) in ["easy", "medium", "hard"].iter().enumerate() {
        let mut solved = 0;
        for game in 0..12 {
            reset(146_520_000);
            sim().now += random() % 100_000;
            install("BRAIN GAMES");
            open(app);
            for _ in 0..(level + 2) % 3 {
                tap(app, 6);
            }
            tap(app, 5);
            if game == 0 {
                shot(&format!("sudoku_{}_{name}", level + 1));
            }
            let mut board = sudoku::cells();
            let given = board;
            assert!(sudoku_solve(&mut board), "a puzzle with no answer");
            // The cursor starts in the middle, so go to the end and around once.
            for i in 0..81 {
                let at = (40 + i) % 81;
                if given[at] == 0 {
                    texts().clear();
                    tap(app, board[at]);
                }
                if i < 80 {
                    tap(app, POUND);
                }
            }
            frames(app, 1700);
            solved += texts().iter().any(|t| t == "SOLVED!") as u32;
            if game == 0 {
                shot(&format!("sudoku_{}_{name}_solved", level + 1));
            }
        }
        check(solved == 12, &format!("{name} puzzles can be solved ({solved} of 12)"));
    }
    check(tap(app, EXIT), "EXIT goes back to the menu");
}

fn sudoku_solve(b: &mut [u8; 81]) -> bool {
    let free = |b: &[u8; 81], i: usize, d: u8| {
        (0..81).all(|j| b[j] != d || !(j / 9 == i / 9 || j % 9 == i % 9 || (j / 27 == i / 27 && j % 9 / 3 == i % 9 / 3)))
    };
    let Some((i, options)) = (0..81)
        .filter(|&i| b[i] == 0)
        .map(|i| (i, (1..=9).filter(|&d| free(b, i, d)).collect::<Vec<u8>>()))
        .min_by_key(|(_, o)| o.len())
    else {
        return true;
    };
    for d in options {
        b[i] = d;
        if sudoku_solve(b) {
            return true;
        }
    }
    b[i] = 0;
    false
}

fn test_code() {
    println!("BRAIN GAMES: Code Breaker");
    let c = codebreak::compare;
    check(c(&[1, 2, 3, 4], &[1, 2, 3, 4]) == (4, 0) && c(&[1, 2, 3, 4], &[4, 3, 2, 1]) == (0, 4), "marks places and colors");
    check(c(&[1, 1, 2, 3], &[1, 4, 1, 1]) == (1, 1) && c(&[5, 5, 5, 6], &[6, 6, 6, 5]) == (0, 2), "counts a repeated color once each");
    let app: Entry = codebreak::entry;
    reset(146_520_000);
    install("BRAIN GAMES");
    open(app);
    shot("code_1_ready");
    tap(app, 4); // 6 colors
    tap(app, 5);
    tap(app, 7);
    tap(app, 1);
    tap(app, 1);
    tap(app, STAR);
    for id in [2, 3, 4, 5] {
        tap(app, id);
    }
    texts().clear();
    tap(app, POUND);
    shot("code_2_checked");
    for _ in 0..9 {
        for id in [1, 1, 2, 2, POUND] {
            tap(app, id);
        }
    }
    shot("code_3_answer");
    frames(app, 4000);
    check(saw("OUT OF TRIES") || saw("CODE BROKEN!"), "ends after ten tries");
    shot("code_4_over");
    check(tap(app, EXIT), "EXIT goes back to the menu");
}

// ---- TOOLBOX ----

fn test_timers() {
    println!("TOOLBOX: timers");
    let app: Entry = timers::entry;
    reset(146_520_000);
    open(app);
    shot("timers_1_watch");
    tap(app, MENU);
    frames(app, 12_300);
    tap(app, POUND);
    frames(app, 5_000);
    tap(app, POUND);
    frames(app, 1_000);
    shot("timers_2_laps");
    check(texts().iter().any(|t| t.starts_with("00:12.")) && texts().iter().any(|t| t.starts_with("00:05.")), "times laps");
    tap(app, STAR);
    for id in [0, 0, 0, 5] {
        tap(app, id);
    }
    shot("timers_3_set");
    texts().clear();
    tap(app, MENU);
    frames(app, 4_800);
    check(!saw("TIME'S UP"), "the countdown isn't early");
    frames(app, 400);
    check(saw("TIME'S UP"), "and ends on time");
    shot("timers_4_up");
    tap(app, 5);
    tap(app, POUND);
    texts().clear();
    tap(app, MENU);
    frames(app, 16_000);
    shot("timers_5_repeats");
    check(saw("TIME'S UP") && saw("REPEATS"), "repeats");
    check(tap(app, EXIT), "EXIT goes back to the menu");
}

fn typed(app: Entry, number: &str) {
    texts().clear();
    for c in number.chars() {
        tap(app, if c == '.' { STAR } else { c as u8 - b'0' });
    }
}

fn test_calculator() {
    println!("TOOLBOX: calculator");
    let app: Entry = rfcalc::entry;
    reset(146_520_000);
    texts().clear();
    open(app);
    shot("calc_1_antenna");
    check(saw("48.5") && saw("19.0"), "a quarter wave for 146.52 MHz is 48.5 cm");
    typed(app, "446");
    check(saw("15.9") && saw("6.2"), "and 15.9 cm for 446 MHz");
    tap(app, DOWN);
    shot("calc_2_power");
    check(saw("37.0 DBM") && saw("15.8 IN 50"), "5 W is 37.0 dBm and 15.8 V");
    typed(app, "50");
    check(saw("47.0 DBM") && saw("10.0 DB"), "50 W is 10 dB more");
    typed(app, "0.5");
    // What was typed stays until a page is opened again.
    tap(app, DOWN);
    shot("calc_3_swr");
    check(saw("4.0 % BACK") && saw("14.0 DB") && saw("0.18 DB"), "SWR 1.5 loses 4% and 0.18 dB");
    typed(app, "3");
    check(saw("25.0 % BACK") && saw("6.0 DB") && saw("1.25 DB"), "SWR 3 loses 25% and 1.25 dB");
    tap(app, DOWN);
    typed(app, "100");
    shot("calc_4_horizon");
    check(saw("14.1 MI") && saw("22.6 KM") && saw("28.2 MI"), "100 ft sees 14.1 miles");
    for _ in 0..9 {
        tap(app, POUND);
    }
    check(saw("TYPE A NUMBER"), "an empty number is no number");
    typed(app, "9999999");
    tap(app, UP);
    typed(app, "9999999");
    tap(app, UP);
    typed(app, "9999999");
    tap(app, UP);
    typed(app, "9999999");
    typed(app, "0.00001");
    check(true, "the largest and smallest numbers don't stop it");
    check(tap(app, EXIT), "EXIT goes back to the menu");
}

fn test_band_guide() {
    println!("TOOLBOX: band guide");
    let app: Entry = bandguide::entry;
    reset(146_520_000);
    texts().clear();
    open(app);
    shot("bands_1_here");
    check(saw("2 METERS") && saw("HERE"), "opens at the home screen's band");
    tap(app, 5);
    check(sim().tuned == 146_520_000 && sim().holds_rx, "5 plays the calling frequency");
    shot("bands_2_playing");
    tap(app, UP);
    check(!sim().holds_rx && saw("AIRCRAFT"), "changing the band stops it");
    tap(app, 5);
    check(sim().modulation == 1, "aircraft are received in AM");
    shot("bands_3_air");
    check(sim().vfo_saved.is_none(), "the home screen isn't changed by listening");
    tap(app, POUND);
    check(sim().vfo_saved == Some((121_500_000, 0)), "# puts it on the home screen");
    for i in 0..13 {
        tap(app, DOWN);
        shot(&format!("bands_4_page{i:02}"));
    }
    check(tap(app, EXIT) && !sim().holds_rx, "EXIT goes back to the menu, silent");
    check(sim().ptt_calls == 0 && sim().tx_enable_calls == 0, "never enables TX");
}

// ---- ACTIVITY LOG ----

fn test_activity_log() {
    println!("ACTIVITY LOG");
    let app: Entry = actlog::entry;
    reset(OUT);
    texts().clear();
    open(app);
    shot("log_1_empty");
    check(sim().tuned == OUT && saw("NOTHING YET"), "listens to the home screen's frequency");
    let t0 = sim().now;
    // 8 s with a short gap in it, a 0.1 s click, and 20 s, weaker.
    add(OUT, 140, -1, move |t| {
        let s = t.wrapping_sub(t0);
        (50_000..90_000).contains(&s) || (95_000..130_000).contains(&s) || (200_000..201_000).contains(&s)
    });
    add(OUT, 100, -1, move |t| (400_000..600_000).contains(&t.wrapping_sub(t0)));
    frames(app, 65_000);
    shot("log_2_list");
    check(saw("2 HEARD") && !saw("3 HEARD"), "a short gap is one transmission, and a click is none");
    let long: Vec<&String> = texts().iter().filter(|t| t.ends_with('S') && t.contains('.')).collect();
    check(long.iter().any(|t| t.starts_with("8.0") || t.starts_with("7.9") || t.starts_with("8.1")), "how long it was");
    check(long.iter().any(|t| t.starts_with("20.") || t.starts_with("19.9")), "and the second one");
    check(saw("-90") && saw("-110"), "and how strong");
    frames(app, 60_000);
    tap(app, MENU);
    shot("log_3_graph");
    let column = |x: usize| (GRAPH.0..GRAPH.1).filter(|&y| sim().fb[y * W + x] == app_theme::pal().accent).count();
    let newest = 153;
    check(column(newest) == 0 && (23..=27).contains(&column(newest - 2)), &format!("a column a minute ({} {} {})", column(newest), column(newest - 1), column(newest - 2)));
    tap(app, MENU);
    let t1 = sim().now;
    add(OUT, 120, -1, move |t| t.wrapping_sub(t1) / 10_000 % 4 == 0);
    frames(app, 1_300_000);
    for _ in 0..5 {
        tap(app, DOWN);
    }
    shot("log_4_full");
    check(saw("100 HEARD"), "keeps the last hundred");
    for _ in 0..200 {
        tap(app, DOWN);
    }
    shot("log_5_end");
    check(matches!(app(&API, AppEvent::Key { id: EXIT, kind: SINGLE }), AppResult::Exit), "EXIT closes it");
    check(sim().ptt_calls == 0 && sim().tx_enable_calls == 0, "never enables TX");
}
const GRAPH: (usize, usize) = (50, 104);

// ---- MORSE ----

const MORSE: [(char, &str); 37] = [
    ('A', ".-"), ('B', "-..."), ('C', "-.-."), ('D', "-.."), ('E', "."), ('F', "..-."), ('G', "--."), ('H', "...."),
    ('I', ".."), ('J', ".---"), ('K', "-.-"), ('L', ".-.."), ('M', "--"), ('N', "-."), ('O', "---"), ('P', ".--."),
    ('Q', "--.-"), ('R', ".-."), ('S', "..."), ('T', "-"), ('U', "..-"), ('V', "...-"), ('W', ".--"), ('X', "-..-"),
    ('Y', "-.--"), ('Z', "--.."), ('0', "-----"), ('1', ".----"), ('2', "..---"), ('3', "...--"), ('4', "....-"),
    ('5', "....."), ('6', "-...."), ('7', "--..."), ('8', "---.."), ('9', "----."), ('/', "-..-."),
];

fn send_letter(app: Entry, code: &str, dot_ms: u32) {
    for mark in code.chars() {
        app(&API, AppEvent::Key { id: 5, kind: PRESS });
        frames(app, if mark == '.' { dot_ms } else { 3 * dot_ms });
        app(&API, AppEvent::Key { id: 5, kind: RELEASE });
        frames(app, dot_ms);
    }
    frames(app, 3 * dot_ms);
}

fn test_practice() {
    println!("MORSE: practice");
    let app: Entry = mkey::entry;
    reset(146_520_000);
    open(app);
    shot("morse_1_lesson");
    texts().clear();
    send_letter(app, ".", 150);
    check(saw("RIGHT"), "E is one dot");
    shot("morse_2_right");
    send_letter(app, "-----", 150);
    check(saw("TRY AGAIN"), "a wrong letter is wrong");
    tap(app, MENU);
    let mut wrong = String::new();
    for (letter, code) in MORSE {
        if letter == '/' {
            continue;
        }
        tap(app, STAR);
        texts().clear();
        send_letter(app, code, 150);
        if !texts().iter().any(|t| t.trim() == letter.to_string()) {
            wrong.push(letter);
        }
    }
    check(wrong.is_empty(), &format!("reads every letter and digit {wrong}"));
    tap(app, STAR);
    texts().clear();
    for code in ["-.-.", "--.-"] {
        send_letter(app, code, 150);
    }
    frames(app, 1500);
    send_letter(app, "-..", 150);
    shot("morse_3_free");
    check(saw("CQ D"), "and the space between words");
    check(tap(app, EXIT), "EXIT goes back to the menu");
    check(sim().ptt_calls == 0 && sim().tx_enable_calls == 0, "never enables TX");
}

/// The marks sent, read from when the tone was on. A dot is 92 ms.
fn heard(tones: &[(u32, bool)]) -> String {
    let mut out = String::new();
    let mut code = String::new();
    let mut flush = |code: &mut String, out: &mut String| {
        if !code.is_empty() {
            out.push(MORSE.iter().find(|m| m.1 == code).map_or('?', |m| m.0));
            code.clear();
        }
    };
    for pair in tones.windows(2) {
        let long = pair[1].0.wrapping_sub(pair[0].0);
        match (pair[0].1, long) {
            (true, 0..=1_500) => code.push('.'),
            (true, 1_501..=4_000) => code.push('-'),
            (true, _) => out.push('_'),
            (false, 0..=1_500) => {}
            (false, 1_501..=4_000) => flush(&mut code, &mut out),
            (false, _) => {
                flush(&mut code, &mut out);
                out.push(' ');
            }
        }
    }
    flush(&mut code, &mut out);
    out.trim().to_string()
}

fn beacon(master: u32) -> Entry {
    reset(master);
    chip_reset();
    install("MORSE");
    let app: Entry = mbeacon::entry;
    open(app);
    app
}

fn type_call(app: Entry) {
    // W1AW: 9 once, 1, 2 once, and 9 again.
    for id in [9, 1, 2, 9] {
        tap(app, id);
    }
}

fn test_beacon() {
    println!("MORSE: fox beacon");
    let app = beacon(146_565_000);
    shot("fox_1_empty");
    tap(app, MENU);
    tap(app, MENU);
    frames(app, 1000);
    check(sim().ptt_calls == 0 && saw("TYPE YOUR CALL SIGN"), "won't send without a call sign");
    type_call(app);
    tap(app, 9);
    frames(app, 1100);
    tap(app, STAR);
    type_call(app);
    for _ in 0..3 {
        tap(app, STAR);
    }
    shot("fox_2_call");
    tap(app, POUND);
    tap(app, POUND);
    tap(app, POUND); // back round to 30 S
    tap(app, MENU);
    shot("fox_3_confirm");
    frames(app, 500);
    check(sim().ptt_calls == 0, "one MENU press only asks");
    tap(app, EXIT);
    check(sim().ptt_calls == 0, "EXIT goes back without sending");
    tap(app, MENU);
    let start = sim().now;
    tap(app, MENU);
    frames(app, 100);
    shot("fox_4_running");
    let sent = heard(&gains());
    check(sent == "_ FOX DE W1AW", &format!("sends a tone and the call sign: {sent}"));
    check(!sim().transmitting && !sim().tx_enabled, "unkeys and locks PTT again when done");
    check(sim().power == 1 && sim().tx_freq == 146_565_000, "Low power, on the home screen's frequency");
    check(chip().tones.iter().all(|&t| t == 7227), "at 700 Hz");
    let calls = sim().ptt_calls;
    let took = sim().now.wrapping_sub(start);
    frames(app, 29_000 - took / 10);
    check(sim().ptt_calls == calls, "then waits");
    frames(app, 3_000);
    check(sim().ptt_calls == calls + 2, "and sends again after 30 seconds");
    let from = sim().now;
    add(146_565_000, 130, -1, move |t| t.wrapping_sub(from) < 600_000);
    frames(app, 50_000);
    shot("fox_5_busy");
    check(sim().ptt_calls == calls + 2, "not while someone is talking");
    frames(app, 15_000);
    check(sim().ptt_calls == calls + 4, "but after they stop");
    tap(app, 5);
    let calls = sim().ptt_calls;
    frames(app, 60_000);
    check(sim().ptt_calls == calls && saw("STOPPED"), "any key stops it");
    texts().clear();
    open(app);
    check(texts().iter().any(|t| t.starts_with("W1A")), "remembers the call sign");
    tap(app, MENU);
    tap(app, MENU);
    frames(app, 3_700_000);
    let calls = sim().ptt_calls;
    frames(app, 100_000);
    check(sim().ptt_calls == calls && saw("AN HOUR IS UP"), "stops by itself after an hour");

    let app = beacon(146_565_000);
    type_call(app);
    chip().ptt_after = 0;
    tap(app, MENU);
    tap(app, MENU);
    chip().timed.clear();
    frames(app, 40_000);
    check(sim().ptt_calls <= 2 && !sim().transmitting && !sim().tx_enabled && saw("STOPPED"), "pressing PTT stops it");

    let app = beacon(146_565_000);
    type_call(app);
    sim().tx_block = true;
    tap(app, MENU);
    tap(app, MENU);
    frames(app, 40_000);
    shot("fox_6_blocked");
    check(gains().is_empty() && !sim().tx_enabled && saw("TX PROHIBITED"), "sends nothing when the radio refuses to transmit");

    let app = beacon(462_562_500);
    type_call(app);
    tap(app, MENU);
    tap(app, MENU);
    frames(app, 40_000);
    check(sim().ptt_calls == 0 && saw("HAM BANDS ONLY"), "refuses to send outside the ham bands");
    check(tap(app, EXIT), "EXIT goes back to the menu");
}

/// Every change of the tone's level while transmitting: when, and whether it was on.
fn gains() -> Vec<(u32, bool)> {
    let mut out: Vec<(u32, bool)> = Vec::new();
    for &(at, on) in &chip().gains {
        if out.last().map_or(true, |l| l.1 != on) {
            out.push((at, on));
        }
    }
    out
}
