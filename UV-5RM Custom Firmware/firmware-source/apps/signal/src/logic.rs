//! SIGNAL: how the radio sounds, on receive and on the air. Bass and treble, the noise
//! filters, the chip's compander, the airband gain rider and the transmit power trim.
//!
//! You hear a change at once, and PTT sends on the home screen's frequency at Low power,
//! so someone else can hear it too. MENU saves. The firmware then uses the settings from
//! start-up on; it knows them only as a list of audio registers and values. The gain
//! rider and the power trim work once the app is closed.

use app_theme::pal;
use bf5rh_abi::{Api, AppEvent, AppResult};

#[path = "../../keep.rs"]
mod keep;

#[cfg(target_os = "none")]
#[path = "../../rf_bus.rs"]
mod bus;

#[cfg(not(target_os = "none"))]
mod bus {
    pub fn write(addr: u8, value: u16) {
        crate::sim_rf_write(addr, value);
    }
    pub fn read(addr: u8) -> u16 {
        crate::sim_rf_read(addr)
    }
}

const SINGLE: u8 = 2;
const REPEAT: u8 = 4;
const STAR: u8 = 10;
const POUND: u8 = 11;
const MENU: u8 = 12;
const EXIT: u8 = 13;
const UP: u8 = 14;
const DOWN: u8 = 15;

const TALL: bool = cfg!(uv21r);
const W: i16 = if TALL { 128 } else { 160 };
const H: i16 = if TALL { 160 } else { 128 };

const FM_RX: u8 = 1;
const AM_RX: u8 = 2;
const TX: u8 = 4;

const ROWS: usize = 13;
const RX_BASS: usize = 0;
const RX_TREBLE: usize = 1;
const RX_HISS: usize = 2;
const RX_DEEMPH: usize = 3;
const RX_EXPAND: usize = 4;
const AM_RIDE: usize = 5;
const AM_WIDTH: usize = 6;
const AM_BASS: usize = 7;
const TX_BASS: usize = 8;
const TX_TREBLE: usize = 9;
const TX_COMP: usize = 10;
const MIC_AGC: usize = 11;
const TX_TRIM: usize = 12;

static DB: [&[u8]; 8] = [b"-3 DB", b"-2 DB", b"-1 DB", b"0", b"+1 DB", b"+2 DB", b"+3 DB", b"+4 DB"];
static OFF_ON: [&[u8]; 2] = [b"OFF", b"ON"];
static ON_OFF: [&[u8]; 2] = [b"ON", b"OFF"];
static TRIM: [&[u8]; 15] = [
    b"-35", b"-30", b"-25", b"-20", b"-15", b"-10", b"-5", b"0", b"+5", b"+10", b"+15", b"+20", b"+25", b"+30", b"+35",
];

/// Each row's name, its choices and which of them is the firmware's own setting.
static TABLE: [(&[u8], &[&[u8]], u8); ROWS] = [
    (b"RX BASS", &DB, 3),
    (b"RX TREBLE", &DB, 3),
    (b"RX HISS FILTER", &OFF_ON, 0),
    (b"RX DE-EMPHASIS", &OFF_ON, 0),
    (b"RX EXPANDER", &[b"OFF", b"1:2", b"1:3"], 0),
    (b"AIR AUTO GAIN", &OFF_ON, 1),
    (b"AIR WIDTH", &[b"4.5 K", b"3.75 K", b"3 K", b"2.5 K", b"2 K"], 1),
    (b"AIR BASS CUT", &OFF_ON, 0),
    (b"TX BASS", &DB, 3),
    (b"TX TREBLE", &DB, 3),
    (b"TX COMPRESSOR", &[b"OFF", b"LIGHT", b"MED", b"HEAVY"], 0),
    (b"MIC AUTO LEVEL", &ON_OFF, 0),
    (b"TX POWER TRIM", &TRIM, 7),
];

/// The chip's words for -3 dB to +4 dB at 3 kHz and at 300 Hz, as in the firmware's driver.
static AT_3K: [u16; 8] = [0xFEF0, 0xFCFA, 0xFA02, 0xF50B, 0xE61C, 0xDF22, 0xD42D, 0xCC35];
static AT_300: [(u16, u16); 8] = [
    (0x935A, 0x2EFF), (0x920B, 0x3010), (0x91C1, 0x3040), (0x9009, 0x31A9),
    (0x8F90, 0x31F3), (0x8F46, 0x31E7), (0x8ED8, 0x3232), (0x8D8F, 0x3359),
];
/// REG 43 for the airband widths, the second one the firmware's.
static AM_WIDTHS: [u16; 5] = [0x7848, 0x4648, 0x3448, 0x2248, 0x1048];

const R_MIC_AGC: u8 = 0x19;
const R_FILTERS: u8 = 0x2B;
const R_COMPANDER: u8 = 0x31;
const COMPANDER_ON: u16 = 8;

/// The registers this app may change.
static REGS: [u8; 12] = [R_MIC_AGC, 0x28, 0x29, R_FILTERS, R_COMPANDER, 0x43, 0x44, 0x45, 0x54, 0x55, 0x74, 0x75];

struct State {
    v: [u8; ROWS],
    saved: [u8; ROWS],
    sel: usize,
    /// The profile as saved: a header and 15 entries.
    entries: [u8; 64],
    count: usize,
    /// What the firmware has in each register, and what this app put there instead.
    base: [u16; REGS.len()],
    mine: [Option<u16>; REGS.len()],
    am: bool,
    tx: bool,
    refused: bool,
    since: u32,
    note: &'static [u8],
    dirty: bool,
}

static mut STATE: State = State {
    v: [0; ROWS],
    saved: [0; ROWS],
    sel: 0,
    entries: [0; 64],
    count: 0,
    base: [0; REGS.len()],
    mine: [None; REGS.len()],
    am: false,
    tx: false,
    refused: false,
    since: 0,
    note: b"",
    dirty: true,
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => enter(api, s),
        AppEvent::Key { id, kind } => return key(api, s, id, kind),
        AppEvent::Tick { dt_100us } => tick(api, s, dt_100us),
        AppEvent::Draw if s.dirty => draw(api, s),
        AppEvent::Draw => {}
        AppEvent::Leave => put_back(s),
    }
    AppResult::Continue
}

fn enter(api: &Api, s: &mut State) {
    for (v, row) in s.v.iter_mut().zip(&TABLE) {
        *v = row.2;
    }
    let mut kept = [0u8; 32];
    if keep::load(api, keep::CHOICES, b'V', &mut kept) {
        for ((v, row), k) in s.v.iter_mut().zip(&TABLE).zip(&kept[4..]) {
            *v = (*k).min(row.1.len() as u8 - 1);
        }
    }
    s.saved = s.v;
    if (api.settings_get)(11) != 1 {
        s.note = b"NEEDS NEWER FIRMWARE";
    }
    let hz = (api.get_master_freq)();
    s.am = (108_000_000..137_000_000).contains(&hz);
    (api.set_modulation)(u8::from(s.am));
    (api.set_rx_freq)(hz);
    (api.set_tx_freq)(hz);
    (api.set_bandwidth)((api.get_master_wide)());
    (api.set_power)(1);
    (api.set_subaudio_rx)(0);
    (api.set_subaudio_tx)(0);
    (api.set_sql_level)((api.settings_get)(0) as u8);
    (api.enter_rx)();
    (api.set_tx_enabled)(true);
    (api.set_backlight_hold)(true);
    build(s);
    apply(s);
}

// ---- the profile ----

fn add(s: &mut State, when: u8, reg: u8, value: u16) {
    let at = 4 + 4 * s.count;
    s.entries[at] = when;
    s.entries[at + 1] = reg;
    s.entries[at + 2..at + 4].copy_from_slice(&value.to_be_bytes());
    s.count += 1;
}

/// Turns the choices into the firmware's list. Rows left alone add nothing, and all of
/// them together make 14 entries, so the 15 places are always enough.
#[inline(never)]
fn build(s: &mut State) {
    s.entries = [0; 64];
    s.count = 0;
    let v = s.v;
    let at = |row: usize| v[row] as usize;
    let moved = |row: usize| v[row] != TABLE[row].2;
    s.entries[0] = b'S';
    s.entries[1] = v[AM_RIDE];
    s.entries[2] = (v[TX_TRIM] as i8 * 5 - 35) as u8;
    for (row, when, reg) in [(RX_BASS, FM_RX | AM_RX, 0x54), (TX_BASS, TX, 0x44)] {
        if moved(row) {
            add(s, when, reg, AT_300[at(row)].0);
            add(s, when, reg + 1, AT_300[at(row)].1);
        }
    }
    for (row, when, reg) in [(RX_TREBLE, FM_RX | AM_RX, 0x75), (TX_TREBLE, TX, 0x74)] {
        if moved(row) {
            add(s, when, reg, AT_3K[at(row)]);
        }
    }
    // REG 2B switches filters off: bit 9 the 3 kHz low-pass, 8 de-emphasis, 10 the
    // 300 Hz high-pass.
    if moved(RX_HISS) || moved(RX_DEEMPH) {
        let off = u16::from(!moved(RX_HISS)) << 9 | u16::from(!moved(RX_DEEMPH)) << 8;
        add(s, FM_RX, R_FILTERS, off);
    }
    if moved(AM_BASS) {
        add(s, AM_RX, R_FILTERS, 0x0100);
    }
    if moved(AM_WIDTH) {
        add(s, AM_RX, 0x43, AM_WIDTHS[at(AM_WIDTH)]);
    }
    // Ratio in 15:14, then the level that stays as it is and the noise level, as the
    // chip's data sheet has them.
    if moved(RX_EXPAND) {
        add(s, FM_RX, 0x28, v[RX_EXPAND] as u16 * 0x4000 | 0x2B38);
        add(s, FM_RX, R_COMPANDER, COMPANDER_ON);
    }
    if moved(TX_COMP) {
        add(s, TX, 0x29, v[TX_COMP] as u16 * 0x4000 | 0x2B40);
        add(s, TX, R_COMPANDER, COMPANDER_ON);
    }
    if moved(MIC_AGC) {
        add(s, TX, R_MIC_AGC, 0x9041);
    }
}

/// Puts the choices in the chip. The firmware writes some of these registers itself on
/// every change between receive and transmit, so what it wrote last is kept to go back to.
fn apply(s: &mut State) {
    let when = if s.tx { TX } else if s.am { AM_RX } else { FM_RX };
    for (i, &reg) in REGS.iter().enumerate() {
        let wish = s.entries[4..4 + 4 * s.count]
            .chunks_exact(4)
            .find(|e| e[0] & when != 0 && e[1] == reg)
            .map(|e| u16::from_be_bytes([e[2], e[3]]));
        if wish.is_none() && s.mine[i].is_none() {
            continue;
        }
        let now = bus::read(reg);
        if s.mine[i] != Some(now) {
            s.base[i] = now;
        }
        let new = match wish {
            // The scrambler and VOX share the compander's register.
            Some(_) if reg == R_COMPANDER => s.base[i] | COMPANDER_ON,
            Some(value) => value,
            None => s.base[i],
        };
        if new != now {
            bus::write(reg, new);
        }
        s.mine[i] = wish.map(|_| new);
    }
}

fn put_back(s: &mut State) {
    s.count = 0;
    apply(s);
}

fn save(api: &Api, s: &mut State) {
    let mut kept = [0u8; 32];
    kept[0] = b'V';
    kept[4..4 + ROWS].copy_from_slice(&s.v);
    let mut profile = s.entries;
    let good = keep::save(api, keep::CHOICES, &mut kept) && keep::save(api, keep::PROFILE, &mut profile);
    if good {
        s.saved = s.v;
    }
    s.note = if good { b"SAVED" } else { b"COULD NOT SAVE" };
}

// ---- keys and time ----

fn key(api: &Api, s: &mut State, id: u8, kind: u8) -> AppResult {
    if kind != SINGLE && kind != REPEAT {
        return AppResult::Continue;
    }
    let most = TABLE[s.sel].1.len() as u8 - 1;
    let v = &mut s.v[s.sel];
    match id {
        UP => s.sel = (s.sel + ROWS - 1) % ROWS,
        DOWN => s.sel = (s.sel + 1) % ROWS,
        POUND => *v = (*v + 1).min(most),
        STAR => *v = v.saturating_sub(1),
        0 => *v = TABLE[s.sel].2,
        MENU if kind == SINGLE => {}
        EXIT if kind == SINGLE => {
            put_back(s);
            return AppResult::Exit;
        }
        _ => return AppResult::Continue,
    }
    s.note = b"";
    build(s);
    apply(s);
    if id == MENU {
        save(api, s);
    }
    s.dirty = true;
    AppResult::Continue
}

fn tick(api: &Api, s: &mut State, dt: u32) {
    let state = (api.tx_state)();
    let (tx, refused) = (state & 1 != 0, state & 2 != 0);
    s.since += dt;
    if tx != s.tx || s.since >= 200 {
        s.since = 0;
        s.dirty |= tx != s.tx;
        s.tx = tx;
        apply(s);
    }
    s.dirty |= refused != s.refused;
    s.refused = refused;
}

// ---- the screen ----

const TOP: i16 = 16;
const TALLNESS: i16 = 10;
const SEEN: usize = ((H - TOP - 10) / TALLNESS) as usize;

fn text(api: &Api, x: i16, y: i16, s: &[u8], fg: u16, bg: u16) {
    (api.draw_text)(x, y, s.as_ptr(), s.len() as u16, fg, bg, 0);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    s.dirty = false;
    (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
    let right: &[u8] = if s.tx { b"TX" } else if s.am { b"AIR" } else { b"FM" };
    app_theme::title(api, b"SIGNAL", right);
    let first = s.sel.saturating_sub(SEEN / 2).min(ROWS.saturating_sub(SEEN));
    for (line, row) in (first..ROWS.min(first + SEEN)).enumerate() {
        let y = TOP + line as i16 * TALLNESS;
        let bg = app_theme::row(api, y, TALLNESS as u16, row == s.sel);
        let (name, choices, plain) = TABLE[row];
        let value = choices[s.v[row] as usize];
        text(api, 8, y + 1, name, p.text, bg);
        let color = if s.v[row] == plain { p.dim } else if s.v[row] == s.saved[row] { p.ok } else { p.warn };
        text(api, W - 8 - value.len() as i16 * 5, y + 1, value, color, bg);
    }
    let (hint, color): (&[u8], u16) = if s.refused {
        (b"TX PROHIBITED HERE", p.alert)
    } else if !s.note.is_empty() {
        (s.note, p.accent)
    } else if s.sel == TX_TRIM && s.v[TX_TRIM] > 7 {
        (b"ABOVE FACTORY: RUNS HOT", p.alert)
    } else if s.v != s.saved {
        (b"MENU SAVES THIS", p.warn)
    } else {
        (b"*/# CHANGE  0 NORMAL", p.dim)
    };
    text(api, 8, H - 9, hint, color, p.bg);
}
