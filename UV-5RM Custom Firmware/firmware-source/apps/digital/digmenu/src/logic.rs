//! DIGITAL's first page: the modes, and the three things they send about you.

use app_theme::pal;
use bf5rh_abi::{Api, AppEvent, AppResult};

#[path = "../../../keep.rs"]
mod keep;
#[path = "../../../station.rs"]
mod station;
use station::Station;

const PRESS: u8 = 0;
const SINGLE: u8 = 2;
const REPEAT: u8 = 4;
const STAR: u8 = 10;
const MENU: u8 = 12;
const EXIT: u8 = 13;
const UP: u8 = 14;
const DOWN: u8 = 15;

const TALL: bool = cfg!(uv21r);
const W: i16 = if TALL { 128 } else { 160 };
const H: i16 = if TALL { 160 } else { 128 };

const ROWS: usize = 6;
static NAMES: [&[u8]; ROWS] = [b"FT8 AND WSPR", b"RTTY AND PICTURES", b"APRS", b"CALL", b"GRID", b"MSG"];
static KEYS: [&[u8]; 10] =
    [b" 0", b".,-/1?!:", b"ABC2", b"DEF3", b"GHI4", b"JKL5", b"MNO6", b"PQRS7", b"TUV8", b"WXYZ9"];
/// How long a key can wait to be pressed again.
const AGAIN: u32 = 10_000;

struct State {
    sel: usize,
    station: Station,
    /// The field being typed, the key that is still open, and the choice on it.
    typing: bool,
    open: Option<(u8, usize)>,
    since: u32,
    changed: bool,
    note: &'static [u8],
    dirty: bool,
}

static mut STATE: State =
    State { sel: 0, station: Station::new(), typing: false, open: None, since: 0, changed: false, note: b"", dirty: true };

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.station.load(api);
            let mut from = [0u8; 1];
            if (api.handoff_read)(from.as_mut_ptr(), 1) == 1 && from[0] < 3 {
                s.sel = from[0] as usize;
            }
        }
        AppEvent::Key { id, kind } => return key(api, s, id, kind),
        AppEvent::Tick { dt_100us } => {
            s.since = s.since.saturating_add(dt_100us);
            if s.open.is_some() && s.since > AGAIN {
                s.open = None;
                s.dirty = true;
            }
        }
        AppEvent::Draw if s.dirty => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn key(api: &Api, s: &mut State, id: u8, kind: u8) -> AppResult {
    if s.typing {
        if kind == PRESS || kind == REPEAT && id == STAR {
            type_key(s, id);
        }
        // On the way up, so that the page behind doesn't get the key.
        if kind == SINGLE && matches!(id, MENU | EXIT | UP | DOWN) {
            s.typing = false;
            s.open = None;
            if s.changed {
                s.note = if s.station.save(api) { b"SAVED" } else { b"COULD NOT SAVE" };
                s.changed = false;
            }
        }
        s.dirty = true;
        return AppResult::Continue;
    }
    if kind != SINGLE {
        return AppResult::Continue;
    }
    s.note = b"";
    s.dirty = true;
    match id {
        UP => s.sel = (s.sel + ROWS - 1) % ROWS,
        DOWN => s.sel = (s.sel + 1) % ROWS,
        MENU if s.sel < 3 => return AppResult::Chain(s.sel as u8 + 1),
        MENU => s.typing = true,
        1..=3 => return AppResult::Chain(id),
        EXIT => return AppResult::Exit,
        _ => {}
    }
    AppResult::Continue
}

fn type_key(s: &mut State, id: u8) {
    let which = s.sel - 3;
    let len = s.station.get(which).len();
    let field = s.station.field(which);
    match id {
        STAR if len > 0 => {
            field[len - 1] = 0;
            s.open = None;
        }
        0..=9 => {
            let set = KEYS[id as usize];
            match s.open {
                Some((k, i)) if k == id => {
                    let i = (i + 1) % set.len();
                    field[len - 1] = set[i];
                    s.open = Some((id, i));
                }
                _ if len < field.len() => {
                    field[len] = set[0];
                    s.open = Some((id, 0));
                }
                _ => return,
            }
            s.since = 0;
        }
        _ => return,
    }
    s.changed = true;
}

fn text(api: &Api, x: i16, y: i16, s: &[u8], fg: u16, bg: u16) {
    (api.draw_text)(x, y, s.as_ptr(), s.len() as u16, fg, bg, 1);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    s.dirty = false;
    (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
    app_theme::title(api, b"DIGITAL", b"");
    if s.typing {
        let which = s.sel - 3;
        text(api, 8, 18, [&b"YOUR CALL SIGN"[..], b"YOUR GRID SQUARE", b"YOUR MESSAGE"][which], p.dim, p.bg);
        let value = s.station.get(which);
        let across = (W as usize - 16) / 6;
        let mut end = (0, 0);
        for (i, part) in value.chunks(across).enumerate() {
            text(api, 8, 34 + 12 * i as i16, part, p.text, p.bg);
            end = (i, part.len());
        }
        if end.1 == across && s.open.is_none() {
            end = (end.0 + 1, 0);
        }
        let x = 8 + 6 * (end.1 as i16 - i16::from(s.open.is_some()));
        (api.fill_rect)(x, 44 + 12 * end.0 as i16, 6, 1, p.accent);
        text(api, 8, H - 24, b"* TAKES ONE AWAY", p.dim, p.bg);
        text(api, 8, H - 12, b"MENU DONE", p.accent, p.bg);
        return;
    }
    for (i, name) in NAMES.iter().enumerate() {
        let y = 16 + 13 * i as i16 + if i > 2 { 5 } else { 0 };
        let bg = app_theme::row(api, y, 13, i == s.sel);
        let mut x = 8;
        if i > 2 {
            text(api, x, y + 2, name, p.dim, bg);
            x += 30;
            let value = s.station.get(i - 3);
            let room = ((W - 6 - x) / 6) as usize;
            let (value, color): (&[u8], u16) =
                if value.is_empty() { (b"NOT SET", p.warn) } else { (&value[..value.len().min(room)], p.text) };
            text(api, x, y + 2, value, color, bg);
        } else {
            text(api, x, y + 2, name, p.text, bg);
        }
    }
    let hint: &[u8] = if !s.note.is_empty() { s.note } else if s.sel < 3 { b"MENU OPEN" } else { b"MENU TYPE" };
    text(api, 8, H - 12, hint, p.accent, p.bg);
}
