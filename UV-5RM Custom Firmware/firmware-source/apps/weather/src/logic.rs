//! WEATHER: measures the seven NOAA Weather Radio channels, tunes the strongest and
//! plays it. Receive only: it never enables the transmitter.

use app_theme::pal;
use bf5rh_abi::{Api, AppEvent, AppResult};

const SINGLE: u8 = 2;
const REPEAT: u8 = 4;
const MENU: u8 = 12;
const EXIT: u8 = 13;
const UP: u8 = 14;
const DOWN: u8 = 15;

/// The UV-21R's upright screen.
const TALL: bool = cfg!(uv21r);
const W: i16 = if TALL { 128 } else { 160 };
const H: i16 = if TALL { 160 } else { 128 };
const ROW_H: i16 = if TALL { 16 } else { 13 };
const BAR_X: i16 = if TALL { 76 } else { 84 };
const BAR_W: i16 = W - BAR_X - 8;
const HINT_Y: i16 = if TALL { 134 } else { 114 };

const COUNT: usize = 7;
const FIRST_HZ: u32 = 162_400_000;
const STEP_HZ: u32 = 25_000;
/// The "WX" number people know each channel by, in frequency order.
const WX: [u8; COUNT] = [2, 4, 5, 3, 6, 7, 1];

const SETTLE: u32 = 1_000; // 100 ms for the receiver after each hop
const SAMPLES: u8 = 8;
const METER: u32 = 2_500; // how often the meter moves while playing
const RAW_MIN: u16 = 40; // -140 dBm
const RAW_SPAN: u16 = 100;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Scan,
    Play,
}

struct State {
    phase: Phase,
    at: usize,
    timer: u32,
    sum: u16,
    taken: u8,
    level: [u16; COUNT],
    sel: usize,
    /// Squelch held open with 0, for a weak station.
    open: bool,
    heard: bool,
    chrome: bool,
    rows: bool,
    meter: bool,
}

static mut STATE: State = State {
    phase: Phase::Scan,
    at: 0,
    timer: 0,
    sum: 0,
    taken: 0,
    level: [0; COUNT],
    sel: 0,
    open: false,
    heard: false,
    chrome: true,
    rows: true,
    meter: false,
};

pub fn entry(api: &Api, event: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match event {
        AppEvent::Enter => {
            s.open = false;
            s.chrome = true;
            scan(api, s);
        }
        AppEvent::Key { id, kind } => return key(api, s, id, kind),
        AppEvent::Tick { dt_100us } => tick(api, s, dt_100us),
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn hz(index: usize) -> u32 {
    FIRST_HZ + index as u32 * STEP_HZ
}

fn receive(api: &Api, index: usize, open: bool) {
    (api.set_modulation)(0);
    (api.set_bandwidth)(true);
    (api.set_subaudio_rx)(0);
    (api.set_sql_level)(1);
    (api.set_monitor)(open);
    (api.set_rx_freq)(hz(index));
    (api.enter_rx)();
}

fn mute(api: &Api) {
    (api.set_holds_rx)(false);
    (api.set_af_out)(false);
    (api.set_speaker)(false);
}

fn scan(api: &Api, s: &mut State) {
    s.phase = Phase::Scan;
    s.at = 0;
    s.sel = 0;
    s.level = [0; COUNT];
    s.heard = false;
    s.rows = true;
    hop(api, s);
}

fn hop(api: &Api, s: &mut State) {
    receive(api, s.at, false);
    // Silent while it looks: the audio comes back when a channel is chosen.
    mute(api);
    s.timer = 0;
    s.sum = 0;
    s.taken = 0;
}

fn play(api: &Api, s: &mut State, index: usize) {
    s.phase = Phase::Play;
    s.sel = index;
    s.timer = 0;
    s.heard = false;
    s.rows = true;
    receive(api, index, s.open);
}

fn tick(api: &Api, s: &mut State, dt: u32) {
    s.timer = s.timer.saturating_add(dt);
    if s.phase == Phase::Scan {
        if s.timer < SETTLE {
            return;
        }
        s.sum += (api.read_rssi)();
        s.taken += 1;
        if s.taken < SAMPLES {
            return;
        }
        s.level[s.at] = s.sum / u16::from(SAMPLES);
        s.at += 1;
        s.rows = true;
        if s.at < COUNT {
            hop(api, s);
        } else {
            let mut best = 0;
            for i in 1..COUNT {
                if s.level[i] > s.level[best] {
                    best = i;
                }
            }
            play(api, s, best);
        }
    } else if s.timer >= METER {
        s.timer = 0;
        let old = s.level[s.sel];
        s.level[s.sel] = (old * 3 + (api.read_rssi)() + 2) / 4;
        let heard = (api.squelch_open)();
        if heard != s.heard {
            s.heard = heard;
            s.rows = true;
        }
        s.meter = true;
    }
}

fn key(api: &Api, s: &mut State, id: u8, kind: u8) -> AppResult {
    if kind != SINGLE && !(kind == REPEAT && matches!(id, UP | DOWN)) {
        return AppResult::Continue;
    }
    match id {
        EXIT => {
            mute(api);
            (api.set_monitor)(false);
            return AppResult::Exit;
        }
        MENU => scan(api, s),
        // A choice made during the scan ends it.
        UP => play(api, s, s.sel.saturating_sub(1)),
        DOWN => play(api, s, (s.sel + 1).min(COUNT - 1)),
        1..=7 => {
            let index = WX.iter().position(|&n| n == id).unwrap_or(0);
            play(api, s, index);
        }
        0 if s.phase == Phase::Play => {
            s.open = !s.open;
            play(api, s, s.sel);
        }
        _ => {}
    }
    AppResult::Continue
}

fn text(api: &Api, x: i16, y: i16, value: &[u8], fg: u16, bg: u16) {
    (api.draw_text)(x, y, value.as_ptr(), value.len() as u16, fg, bg, 1);
}

fn bar(api: &Api, s: &State, i: usize) {
    let p = pal();
    let on = i == s.sel && s.phase == Phase::Play;
    let y = 16 + i as i16 * ROW_H + ROW_H / 2 - 3;
    let full = u32::from(s.level[i].clamp(RAW_MIN, RAW_MIN + RAW_SPAN) - RAW_MIN) * BAR_W as u32;
    let len = (full / u32::from(RAW_SPAN)) as i16;
    (api.fill_rect)(BAR_X, y, len as u16, 6, if on { p.ok } else { p.accent });
    (api.fill_rect)(BAR_X + len, y, (BAR_W - len) as u16, 6, p.card_hi);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if s.chrome {
        s.chrome = false;
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        if TALL {
            text(api, 8, HINT_Y, b"MENU RESCAN", p.dim, p.bg);
            text(api, 8, HINT_Y + 12, b"0 OPEN  1-7 WX", p.dim, p.bg);
        } else {
            text(api, 8, HINT_Y, b"MENU RESCAN  0 OPEN", p.dim, p.bg);
        }
    }
    if s.rows {
        s.rows = false;
        s.meter = false;
        let status: &[u8] = match (s.phase, s.open, s.heard) {
            (Phase::Scan, ..) => b"SCAN",
            (_, true, _) => b"OPEN",
            (_, _, true) => b"ON AIR",
            _ => b"WEAK",
        };
        app_theme::title(api, b"WEATHER", status);
        for i in 0..COUNT {
            let y = 16 + i as i16 * ROW_H;
            let on = i == s.sel && s.phase == Phase::Play;
            let bg = app_theme::row(api, y, ROW_H as u16, on);
            let mut label = *b"162.400 WX0";
            // Every channel is a multiple of 25 kHz from 162.400.
            let khz = 400 + i as u16 * 25;
            label[4] = b'0' + (khz / 100) as u8;
            label[5] = b'0' + (khz / 10 % 10) as u8;
            label[6] = b'0' + (khz % 10) as u8;
            label[10] = b'0' + WX[i];
            let ty = y + (ROW_H - 10) / 2;
            text(api, 8, ty, &label[..7], if on { p.text } else { p.dim }, bg);
            text(api, 53, ty, &label[8..], if on { p.accent } else { p.dim }, bg);
            bar(api, s, i);
        }
    } else if s.meter {
        s.meter = false;
        bar(api, s, s.sel);
    }
}
