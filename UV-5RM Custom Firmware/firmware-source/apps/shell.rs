//! What the games in ARCADE 2, BOARD GAMES and BRAIN GAMES do alike: the opening panel,
//! levels, pausing, the end of a game and the best score. A game brings its rules and its
//! drawing. Silent, like the older packs, because the radio's tone function transmits.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

#[allow(dead_code)]
pub const TALL: bool = H > W;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    /// The game is over, and the final position stays on screen for a moment.
    Showing,
    Over,
}

pub struct Shell {
    pub phase: Phase,
    pub rng: Rng,
    pub held: Held,
    pub level: u8,
    best: u32,
    have_best: bool,
    new_best: bool,
    full: bool,
    timer: u32,
    won: bool,
    message: &'static [u8],
    score: Option<u32>,
}

pub trait Game {
    const PKG: &'static [u8];
    const ID: u8;
    const TITLE: &'static [u8];
    const HELP: [&'static [u8]; 2];
    /// The score is a time in seconds, so less is better.
    const TIME: bool = false;
    /// MENU pauses. False when the game uses MENU itself.
    const PAUSES: bool = true;
    const LEVELS: &'static [&'static [u8]] = &[];

    fn start(&mut self, sh: &mut Shell);
    /// Every key while playing, except EXIT, and MENU if it pauses.
    fn key(&mut self, api: &Api, sh: &mut Shell, id: u8, kind: u8);
    fn tick(&mut self, _: &Api, _: &mut Shell, _dt: u32) {}
    /// `full`: the field was just cleared.
    fn draw(&mut self, api: &Api, sh: &Shell, full: bool);
    /// What leaving part-way is worth.
    fn partial(&self) -> Option<u32> {
        None
    }
}

impl Shell {
    pub const fn new() -> Shell {
        Shell {
            phase: Phase::Ready,
            rng: Rng::new(),
            held: Held::new(),
            level: 0,
            best: 0,
            have_best: false,
            new_best: false,
            full: true,
            timer: 0,
            won: false,
            message: b"",
            score: None,
        }
    }

    fn go(&mut self, phase: Phase) {
        self.phase = phase;
        self.full = true;
    }

    #[inline(never)]
    fn record(&mut self, api: &Api, pkg: &[u8], id: u8, time: bool, score: u32) {
        let better = if time { score < self.best } else { score > self.best };
        if (score > 0 || time) && (!self.have_best || better) {
            self.best = score;
            self.have_best = true;
            self.new_best = true;
            scores::save(api, pkg, id, score);
        }
    }

    /// Ends the game. The position stays visible for `show_ms` before the panel covers it.
    pub fn end<G: Game>(&mut self, api: &Api, won: bool, message: &'static [u8], score: Option<u32>, show_ms: u32) {
        self.won = won;
        self.message = message;
        self.score = score;
        self.new_best = false;
        if let Some(v) = score {
            self.record(api, G::PKG, G::ID, G::TIME, v);
        }
        self.timer = show_ms * 10;
        self.phase = Phase::Showing;
    }
}

pub fn run<G: Game>(g: &mut G, sh: &mut Shell, api: &Api, ev: AppEvent) -> AppResult {
    match ev {
        AppEvent::Enter => {
            sh.rng.seed(api);
            sh.held.clear();
            let best = scores::get(api, G::PKG, G::ID);
            sh.have_best = best.is_some();
            sh.best = best.unwrap_or(0);
            sh.level = u8::from(G::LEVELS.len() > 1);
            sh.go(Phase::Ready);
            g.start(sh);
            (api.set_backlight_hold)(true);
        }
        AppEvent::Leave => (api.set_backlight_hold)(false),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => {
            if matches!(sh.phase, Phase::Playing | Phase::Paused) {
                if let Some(v) = g.partial() {
                    sh.record(api, G::PKG, G::ID, G::TIME, v);
                }
            }
            return to_menu(api, G::ID - 1);
        }
        AppEvent::Key { id, kind } => {
            sh.held.update(id, kind);
            let go = kind == PRESS && matches!(id, 5 | KEY_MENU);
            match sh.phase {
                Phase::Playing if G::PAUSES && id == KEY_MENU => {
                    if kind == PRESS {
                        sh.go(Phase::Paused);
                    }
                }
                Phase::Playing => g.key(api, sh, id, kind),
                Phase::Paused if go => sh.go(Phase::Playing),
                Phase::Ready | Phase::Over if go => {
                    sh.rng.seed(api);
                    sh.held.clear();
                    sh.go(Phase::Playing);
                    g.start(sh);
                }
                Phase::Ready | Phase::Over if kind == PRESS && G::LEVELS.len() > 1 => {
                    let n = G::LEVELS.len() as u8;
                    match Dir::of_key(id) {
                        Some(Dir::Left | Dir::Down) => sh.level = (sh.level + n - 1) % n,
                        Some(_) => sh.level = (sh.level + 1) % n,
                        None => return AppResult::Continue,
                    }
                    sh.full = true;
                }
                _ => {}
            }
        }
        AppEvent::Tick { dt_100us } => match sh.phase {
            Phase::Playing => g.tick(api, sh, dt_100us),
            Phase::Showing => {
                sh.timer = sh.timer.saturating_sub(dt_100us);
                if sh.timer == 0 {
                    sh.go(Phase::Over);
                }
            }
            _ => {}
        },
        AppEvent::Draw => {
            let full = core::mem::replace(&mut sh.full, false);
            if full {
                (api.fill_rect)(0, BAR, W as u16, (H - BAR) as u16, pal().bg);
                bar(api, G::TITLE);
            }
            if full || matches!(sh.phase, Phase::Playing | Phase::Showing) {
                g.draw(api, sh, full);
            }
            if full {
                panels(api, sh, G::TITLE, &G::HELP, G::LEVELS, G::TIME);
            }
        }
    }
    AppResult::Continue
}

/// Minutes and seconds at the right of the title bar.
#[allow(dead_code)]
pub fn clock(api: &Api, secs: u32) {
    let p = pal();
    let zero: &[u8] = if secs % 60 < 10 { b":0" } else { b":" };
    let line = Line::new().n(api, secs / 60).s(zero).n(api, secs % 60);
    text_right(api, W - 4, 2, line.as_bytes(), p.text, p.card, F6);
}

/// Moves a board cursor with 2 4 6 8 or the arrows, wrapping at the edges.
#[allow(dead_code)]
pub fn steer(cur: &mut (u8, u8), id: u8, kind: u8, cols: u8, rows: u8) -> bool {
    match Dir::of_key(id) {
        Some(dir) if matches!(kind, PRESS | REPEAT) => {
            cur.0 = (cur.0 as i16 + dir.dx()).rem_euclid(cols as i16) as u8;
            cur.1 = (cur.1 as i16 + dir.dy()).rem_euclid(rows as i16) as u8;
            true
        }
        _ => false,
    }
}

#[inline(never)]
fn panels(api: &Api, sh: &Shell, title: &[u8], help: &[&[u8]; 2], levels: &[&[u8]], time: bool) {
    let p = pal();
    let mut level = Line::new();
    if let Some(name) = levels.get(sh.level as usize) {
        level = level.s(b"< ").s(name).s(b" >");
    }
    let mut lines: [(&[u8], u16); 5] = [(b"", p.text); 5];
    let mut n = 0;
    let mut add = |s, c| {
        lines[n] = (s, c);
        n += 1;
    };
    let unit: &[u8] = if time { b" S" } else { b"" };
    let score = Line::new().s(if time { b"TIME " } else { b"SCORE " }).n(api, sh.score.unwrap_or(0)).s(unit);
    let best = Line::new().s(b"BEST ").n(api, sh.best).s(unit);
    match sh.phase {
        Phase::Ready => {
            add(title, p.accent);
            add(help[0], p.text);
            add(help[1], p.text);
            if !levels.is_empty() {
                add(level.as_bytes(), p.ok);
            }
            add(b"5 START", p.text);
        }
        Phase::Paused => {
            add(b"PAUSED", p.accent);
            add(b"5 RESUME", p.text);
            add(b"EXIT QUIT", p.dim);
        }
        Phase::Over => {
            add(sh.message, if sh.won { p.ok } else { p.alert });
            if sh.score.is_some() {
                add(score.as_bytes(), p.text);
            }
            if sh.new_best {
                add(b"NEW BEST!", p.ok);
            } else if sh.have_best {
                add(best.as_bytes(), p.dim);
            }
            if !levels.is_empty() {
                add(level.as_bytes(), p.accent);
            }
            add(b"5 PLAY AGAIN", p.text);
        }
        _ => return,
    }
    panel(api, &lines[..n]);
}
