use bf5rh_abi::{Api, AppEvent, AppResult};

const MENU: u8 = 12;
const EXIT: u8 = 13;
const PRESS: u8 = 0;
const SINGLE: u8 = 2;

const COLS: usize = 24;
const ROWS: usize = 16;
const CELLS: usize = COLS * ROWS;
const INITIAL_LEN: usize = 3;
const PITCH: u16 = 6;
const LEFT: i16 = 8;
const TOP: i16 = 17;
const BG: u16 = 0x0842;
const BORDER: u16 = 0x4a89;
const INK: u16 = 0xffff;
const LIME: u16 = 0xaf49;
const GREEN: u16 = 0x4d67;
const ORANGE: u16 = 0xfd22;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ready,
    Playing,
    Paused,
    GameOver,
    Won,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Empty,
    Body,
    Head,
    Food,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Right,
    Left,
    Up,
    Down,
}

impl Direction {
    fn from_key(id: u8) -> Option<Self> {
        match id {
            2 | 14 => Some(Self::Up),
            4 => Some(Self::Left),
            6 => Some(Self::Right),
            8 | 15 => Some(Self::Down),
            _ => None,
        }
    }

    fn horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    fn next_cell(self, cell: usize) -> Option<usize> {
        match self {
            Self::Up if cell >= COLS => Some(cell - COLS),
            Self::Down if cell < CELLS - COLS => Some(cell + COLS),
            Self::Left if cell % COLS != 0 => Some(cell - 1),
            Self::Right if cell % COLS != COLS - 1 => Some(cell + 1),
            _ => None,
        }
    }
}

struct Game {
    board: [Tile; CELLS],
    painted: [Tile; CELLS],
    body: [u16; CELLS],
    tail: usize,
    len: usize,
    phase: Phase,
    direction: Direction,
    turn: Option<Direction>,
    elapsed: u32,
    random: u32,
    dirty: bool,
    redraw_frame: bool,
    redraw_score: bool,
}

impl Game {
    const fn new() -> Self {
        Self {
            board: [Tile::Empty; CELLS],
            painted: [Tile::Empty; CELLS],
            body: [0; CELLS],
            tail: 0,
            len: 0,
            phase: Phase::Ready,
            direction: Direction::Right,
            turn: None,
            elapsed: 0,
            random: 0,
            dirty: false,
            redraw_frame: false,
            redraw_score: false,
        }
    }

    fn reset(&mut self, seed: u32, phase: Phase) {
        self.board.fill(Tile::Empty);
        self.tail = 0;
        self.len = INITIAL_LEN;
        self.direction = Direction::Right;
        self.turn = None;
        self.random = seed;
        let start = ROWS / 2 * COLS + 5;
        for i in 0..INITIAL_LEN {
            self.body[i] = (start + i) as u16;
            self.board[start + i] = Tile::Body;
        }
        self.board[start + INITIAL_LEN - 1] = Tile::Head;
        self.board[start + 7] = Tile::Food;
        self.set_phase(phase);
    }

    fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
        self.elapsed = 0;
        self.dirty = true;
        self.redraw_frame = true;
    }

    fn menu(&mut self, seed: u32) {
        match self.phase {
            Phase::Ready | Phase::Paused => self.set_phase(Phase::Playing),
            Phase::Playing => self.set_phase(Phase::Paused),
            Phase::GameOver | Phase::Won => self.reset(seed, Phase::Playing),
        }
    }

    fn steer(&mut self, direction: Direction) {
        // One turn per step prevents two quick presses from reversing into the neck.
        if self.phase == Phase::Playing
            && self.turn.is_none()
            && direction.horizontal() != self.direction.horizontal()
        {
            self.turn = Some(direction);
        }
    }

    fn score(&self) -> usize {
        self.len - INITIAL_LEN
    }

    fn tick(&mut self, dt: u32) {
        if self.phase != Phase::Playing {
            return;
        }
        let period = 2_600 - (self.score() as u32 * 75).min(1_500);
        self.elapsed = self.elapsed.saturating_add(dt);
        if self.elapsed >= period {
            self.elapsed %= period;
            self.step();
        }
    }

    fn step(&mut self) {
        if let Some(turn) = self.turn.take() {
            self.direction = turn;
        }
        let head = self.body[(self.tail + self.len - 1) % CELLS] as usize;
        let Some(next) = self.direction.next_cell(head) else {
            self.set_phase(Phase::GameOver);
            return;
        };
        let tail = self.body[self.tail] as usize;
        if self.board[next] == Tile::Body && next != tail {
            self.set_phase(Phase::GameOver);
            return;
        }
        let grow = self.board[next] == Tile::Food;
        self.board[head] = Tile::Body;
        self.body[(self.tail + self.len) % CELLS] = next as u16;
        if grow {
            self.len += 1;
            if self.len == CELLS {
                self.set_phase(Phase::Won);
            } else {
                self.spawn_food();
                self.redraw_score = true;
            }
        } else {
            self.board[tail] = Tile::Empty;
            self.tail = (self.tail + 1) % CELLS;
        }
        self.board[next] = Tile::Head;
        self.dirty = true;
    }

    fn spawn_food(&mut self) {
        self.random = self.random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let index = (self.random >> 16) as usize % (CELLS - self.len);
        if let Some(tile) = self.board.iter_mut().filter(|tile| **tile == Tile::Empty).nth(index) {
            *tile = Tile::Food;
        }
    }

    fn draw(&mut self, api: &Api) {
        self.dirty = false;
        if self.redraw_frame {
            self.redraw_frame = false;
            (api.fill_rect)(0, 0, 160, 128, BG);
            let width = COLS as u16 * PITCH;
            let height = ROWS as u16 * PITCH;
            (api.fill_rect)(LEFT - 1, TOP - 1, width + 2, 1, BORDER);
            (api.fill_rect)(LEFT - 1, TOP + height as i16, width + 2, 1, BORDER);
            (api.fill_rect)(LEFT - 1, TOP, 1, height, BORDER);
            (api.fill_rect)(LEFT + width as i16, TOP, 1, height, BORDER);
            self.painted.fill(Tile::Empty);
            let title: &[u8] = match self.phase {
                Phase::Paused => b"PAUSED",
                Phase::GameOver => b"GAME OVER",
                Phase::Won => b"YOU WIN",
                _ => b"SNAKE",
            };
            let footer: &[u8] = match self.phase {
                Phase::Ready => b"MENU START   EXIT BACK",
                Phase::Playing => b"MENU PAUSE   EXIT BACK",
                Phase::Paused => b"MENU RESUME  EXIT BACK",
                Phase::GameOver | Phase::Won => b"MENU RETRY   EXIT BACK",
            };
            draw_text(api, 8, 3, title, LIME);
            draw_text(api, 94, 3, b"SCORE", INK);
            self.redraw_score = true;
            draw_text(api, 8, 116, footer, INK);
            if self.phase == Phase::Ready {
                draw_text(api, 32, 48, b"2 4 6 8 TO STEER", INK);
            }
        }
        if self.redraw_score {
            self.redraw_score = false;
            let mut score = [0; 10];
            let len = (api.fmt_u32)(self.score() as u32, score.as_mut_ptr()) as usize;
            draw_text(api, 131, 3, &score[..len], INK);
        }
        for (i, &tile) in self.board.iter().enumerate() {
            if tile == self.painted[i] {
                continue;
            }
            self.painted[i] = tile;
            let color = match tile {
                Tile::Empty => BG,
                Tile::Body => GREEN,
                Tile::Head => LIME,
                Tile::Food => ORANGE,
            };
            let x = LEFT + (i % COLS) as i16 * PITCH as i16;
            let y = TOP + (i / COLS) as i16 * PITCH as i16;
            (api.fill_rect)(x, y, PITCH - 1, PITCH - 1, color);
        }
    }
}

fn draw_text(api: &Api, x: i16, y: i16, label: &[u8], color: u16) {
    (api.draw_text)(x, y, label.as_ptr(), label.len() as u16, color, BG, 1);
}

static mut GAME: Game = Game::new();

pub fn entry(api: &Api, event: AppEvent) -> AppResult {
    let game = unsafe { &mut *core::ptr::addr_of_mut!(GAME) };
    match event {
        AppEvent::Enter => {
            game.reset((api.uptime_100us)(), Phase::Ready);
            (api.set_backlight_hold)(true);
        }
        AppEvent::Key { id: EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: MENU, kind: SINGLE } => game.menu((api.uptime_100us)()),
        AppEvent::Key { id, kind: PRESS } => {
            if let Some(direction) = Direction::from_key(id) {
                game.steer(direction);
            }
        }
        AppEvent::Tick { dt_100us } => game.tick(dt_100us),
        AppEvent::Draw if game.dirty => game.draw(api),
        AppEvent::Leave => (api.set_backlight_hold)(false),
        _ => {}
    }
    AppResult::Continue
}
