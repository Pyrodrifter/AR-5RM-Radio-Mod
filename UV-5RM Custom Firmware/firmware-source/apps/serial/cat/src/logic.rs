//! PC CONTROL: a computer reads and sets the frequency, mode and squelch over the
//! programming cable, at 115200 baud. The radio answers like a Kenwood TS-480, which
//! Hamlib (rigctl), and with it WSJT-X, fldigi and Gpredict, can talk to.
//!
//! The computer can transmit only after you allow it here with MENU, and only until the
//! app closes. It stops by itself after three minutes, or when the computer has said
//! nothing for 30 seconds. Leaving puts the home screen's settings back.

use app_theme::pal;
use bf5rh_abi::{Api, AppEvent, AppResult};

#[path = "../../port.rs"]
mod port;

const SINGLE: u8 = 2;
const MENU: u8 = 12;
const EXIT: u8 = 13;

const TALL: bool = cfg!(uv21r);
const W: i16 = if TALL { 128 } else { 160 };
const H: i16 = if TALL { 160 } else { 128 };

const FM: u8 = b'4';
const AM: u8 = b'5';
const LONGEST_TX: u32 = 180 * 10_000;
const QUIET: u32 = 30 * 10_000;
/// How long the chip takes to measure a new frequency, in 0.1 ms.
const SETTLE: u32 = 30;

struct State {
    /// VFO A and B, in Hz.
    vfo: [u32; 2],
    /// Which one receives and which one transmits.
    rx: usize,
    tx: usize,
    /// The split is only the home channel's repeater offset. It ends when the computer tunes
    /// away, or it would go on sending to the repeater.
    offset: bool,
    mode: u8,
    /// Receive as the chip has it: frequency and mode.
    tuned: (u32, u8),
    squelch: u8,
    power: u8,
    line: [u8; 24],
    len: usize,
    allowed: bool,
    keyed: bool,
    since: u32,
    heard: u32,
    linked: bool,
    note: &'static [u8],
    dirty: bool,
}

static mut STATE: State = State {
    vfo: [0; 2],
    rx: 0,
    tx: 0,
    offset: false,
    mode: FM,
    tuned: (0, 0),
    squelch: 0,
    power: 0,
    line: [0; 24],
    len: 0,
    allowed: false,
    keyed: false,
    since: 0,
    heard: 0,
    linked: false,
    note: b"",
    dirty: true,
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => enter(api, s),
        AppEvent::Key { id, kind: SINGLE } => match id {
            MENU => {
                unkey(api, s, b"");
                s.allowed = !s.allowed;
                (api.set_tx_enabled)(s.allowed);
                s.dirty = true;
            }
            EXIT => {
                unkey(api, s, b"");
                (api.set_tx_enabled)(false);
                (api.set_backlight_hold)(false);
                (api.handoff_write)(&0, 1);
                return AppResult::Chain(0);
            }
            _ => {}
        },
        AppEvent::Tick { .. } => tick(api, s),
        AppEvent::Draw if s.dirty => draw(api, s),
        AppEvent::Leave => unkey(api, s, b""),
        _ => {}
    }
    AppResult::Continue
}

fn is_air(hz: u32) -> bool {
    (108_000_000..137_000_000).contains(&hz)
}

fn enter(api: &Api, s: &mut State) {
    let hz = (api.get_master_freq)();
    // The home screen's channel: power, tones, and a repeater's offset as split.
    let mut side = [0u8; 17];
    (api.side_cfg_read)(side.as_mut_ptr(), side.len() as u16);
    let offset = u32::from_le_bytes([side[7], side[8], side[9], side[10]]);
    s.vfo = [hz, match side[6] {
        1 => hz.saturating_add(offset),
        2 => hz.saturating_sub(offset),
        _ => hz,
    }];
    s.tx = usize::from(s.vfo[1] != hz);
    s.offset = s.tx != 0;
    s.mode = if is_air(hz) { AM } else { FM };
    s.power = side[1];
    s.squelch = (api.settings_get)(0).min(9) as u8;
    (api.set_power)(s.power);
    (api.set_subaudio_rx)(u16::from_le_bytes([side[2], side[3]]));
    (api.set_subaudio_tx)(u16::from_le_bytes([side[4], side[5]]));
    (api.set_bandwidth)(side[0] != 0);
    (api.set_sql_level)(s.squelch);
    (api.set_tx_enabled)(false);
    (api.set_backlight_hold)(true);
    s.heard = (api.uptime_100us)();
    if !port::ready(api) {
        s.note = b"NEEDS NEWER FIRMWARE";
    }
    tune(api, s);
}

/// The FD6818 covers 16-560 and 740-1120 MHz.
fn tunable(hz: u32) -> bool {
    matches!(hz, 16_000_000..=560_000_000 | 740_000_000..=1_120_000_000)
}

/// Brings receive in line with the VFOs. A small step, as programs that follow a
/// satellite send every second, doesn't interrupt the sound.
fn tune(api: &Api, s: &mut State) {
    let hz = s.vfo[s.rx];
    if s.keyed || s.tuned == (hz, s.mode) {
        return;
    }
    (api.set_rx_freq)(hz);
    (api.set_tx_freq)(s.vfo[s.tx]);
    if s.tuned.1 == s.mode && s.tuned.0.abs_diff(hz) < 1_000_000 {
        (api.retune_rx)(hz, (api.get_master_wide)());
    } else {
        (api.set_modulation)(u8::from(s.mode == AM));
        (api.enter_rx)();
    }
    s.tuned = (hz, s.mode);
    s.dirty = true;
}

fn key_up(api: &Api, s: &mut State) -> bool {
    if !s.allowed {
        s.note = b"PC WANTED TO SEND";
        s.dirty = true;
        return false;
    }
    if s.keyed {
        return true;
    }
    (api.set_tx_freq)(s.vfo[s.tx]);
    (api.set_ptt)(true);
    s.keyed = (api.tx_state)() & 1 != 0;
    s.since = (api.uptime_100us)();
    s.note = if s.keyed { b"" } else { b"TX PROHIBITED HERE" };
    s.dirty = true;
    s.keyed
}

fn unkey(api: &Api, s: &mut State, note: &'static [u8]) {
    if s.keyed {
        (api.set_ptt)(false);
        s.keyed = false;
        s.tuned.0 = 0;
        s.note = note;
        s.dirty = true;
        tune(api, s);
    }
}

fn tick(api: &Api, s: &mut State) {
    let now = (api.uptime_100us)();
    while let Some(b) = port::byte(api) {
        s.heard = now;
        s.dirty |= !s.linked;
        s.linked = true;
        if b == b';' {
            let line = s.line;
            let len = core::mem::take(&mut s.len);
            // Too long to be a command: forget it.
            if len <= line.len() {
                command(api, s, &line[..len]);
            }
        } else if b > b' ' {
            if s.len < s.line.len() {
                s.line[s.len] = b.to_ascii_uppercase();
            }
            s.len = (s.len + 1).min(s.line.len() + 1);
        }
    }
    // Read again: a command may just have keyed the radio, a moment after `now`.
    let now = (api.uptime_100us)();
    let quiet = now.wrapping_sub(s.heard) > QUIET;
    if s.keyed {
        // The firmware ends it too, at the time-out of SETTINGS.
        if (api.tx_state)() & 1 == 0 {
            unkey(api, s, b"TX ENDED");
        } else if now.wrapping_sub(s.since) > LONGEST_TX {
            unkey(api, s, b"3 MINUTES ARE UP");
        } else if quiet {
            unkey(api, s, b"PC WENT QUIET");
        }
    }
    if quiet && s.linked {
        s.linked = false;
        s.dirty = true;
    }
}

// ---- commands ----

struct Reply {
    b: [u8; 40],
    n: usize,
}

impl Reply {
    fn s(&mut self, s: &[u8]) -> &mut Self {
        self.b[self.n..self.n + s.len()].copy_from_slice(s);
        self.n += s.len();
        self
    }
    fn n(&mut self, mut v: u32, digits: usize) -> &mut Self {
        for i in (0..digits).rev() {
            self.b[self.n + i] = b'0' + (v % 10) as u8;
            v /= 10;
        }
        self.n += digits;
        self
    }
}

fn number(s: &[u8]) -> Option<u32> {
    if s.is_empty() {
        return None;
    }
    s.iter().try_fold(0u32, |n, c| c.is_ascii_digit().then(|| n.checked_mul(10)?.checked_add((c - b'0') as u32)).flatten())
}

fn command(api: &Api, s: &mut State, line: &[u8]) {
    let mut r = Reply { b: [0; 40], n: 0 };
    let good = line.len() >= 2 && answer(api, s, [line[0], line[1]], &line[2..], &mut r);
    if !good {
        r.n = 0;
        r.s(b"?");
    }
    if r.n > 0 {
        r.s(b";");
        port::send(&r.b[..r.n]);
    }
}

/// Carries out one command. A question gets its answer in `r`, an order gets none.
fn answer(api: &Api, s: &mut State, name: [u8; 2], rest: &[u8], r: &mut Reply) -> bool {
    let asked = rest.is_empty();
    let value = number(rest);
    match &name {
        b"ID" if asked => r.s(b"ID020"),
        b"FA" | b"FB" => {
            let i = usize::from(name[1] == b'B');
            if asked {
                r.s(&name).n(s.vfo[i], 11)
            } else {
                let Some(hz) = value.filter(|&hz| tunable(hz)) else { return false };
                // Into and out of the airband, the mode follows as on the home screen.
                if i == s.rx && is_air(hz) != is_air(s.vfo[i]) {
                    s.mode = if is_air(hz) { AM } else { FM };
                }
                if core::mem::take(&mut s.offset) && i == 0 && hz != s.vfo[0] {
                    s.vfo[1] = hz;
                    s.tx = 0;
                }
                s.vfo[i] = hz;
                s.dirty = true;
                tune(api, s);
                r
            }
        }
        b"FR" | b"FT" => {
            let which = if name[1] == b'R' { &mut s.rx } else { &mut s.tx };
            if asked {
                r.s(&name).n(*which as u32, 1)
            } else {
                let Some(v @ 0..=1) = value else { return false };
                *which = v as usize;
                s.offset = false;
                // As on a TS-480: choosing the receiver ends split.
                if name[1] == b'R' {
                    s.tx = s.rx;
                }
                s.dirty = true;
                tune(api, s);
                r
            }
        }
        b"MD" if asked => r.s(&[b'M', b'D', s.mode]),
        b"MD" => {
            if rest != [FM] && rest != [AM] {
                return false;
            }
            s.mode = rest[0];
            tune(api, s);
            r
        }
        b"IF" if asked => {
            let split = u32::from(s.rx != s.tx);
            let (hz, keyed, mode, rx) = (s.vfo[s.rx], u32::from(s.keyed), s.mode, s.rx as u32);
            r.s(b"IF").n(hz, 11).s(b"     +0000000").n(0, 2).n(keyed, 1).s(&[mode]).n(rx, 1).n(0, 1).n(split, 1).s(b"0000")
        }
        b"TX" if asked || rest.len() == 1 => {
            if !key_up(api, s) {
                return false;
            }
            r
        }
        b"RX" => {
            unkey(api, s, b"");
            r
        }
        // The signal, 0 to 20 with S9 at 10, and the squelch.
        b"SM" => {
            let over = ((api.read_rssi)() as i32 - 160 + 141).clamp(0, 96) as u32;
            r.s(b"SM0").n(if s.keyed { 0 } else { (over * 10 / 48).min(20) }, 4)
        }
        b"SQ" if rest == b"0" => r.s(b"SQ0").n((s.squelch as u32 * 255 + 4) / 9, 3),
        b"SQ" => {
            let Some(v @ 0..=255) = rest.get(1..).and_then(number) else { return false };
            s.squelch = ((v * 9 + 127) / 255) as u8;
            (api.set_sql_level)(s.squelch);
            s.tuned.1 = 0;
            tune(api, s);
            r
        }
        // About 2, 5 and 8 watts.
        b"PC" if asked => r.s(b"PC").n(match s.power { 1 => 2, 2 => 5, _ => 8 }, 3),
        b"PC" => {
            let Some(v) = value else { return false };
            s.power = match v { 0..=3 => 1, 4..=6 => 2, _ => 0 };
            (api.set_power)(s.power);
            r
        }
        // Not a TS-480's: the signal along a stretch of band, for a band scope on the computer.
        // ZS, start and step in Hz (11 and 6 digits), number of steps (3 digits). Answers with
        // two hex digits a step, dBm + 160.
        b"ZS" if rest.len() == 20 && !s.keyed => {
            let (Some(start), Some(step), Some(count @ 1..=256)) = (number(&rest[..11]), number(&rest[11..17]), number(&rest[17..])) else {
                return false;
            };
            let end = start as u64 + step as u64 * (count - 1) as u64;
            if !tunable(start) || end > u32::MAX as u64 || !tunable(end as u32) {
                return false;
            }
            sweep(api, start, step, count);
            // Back to listening, sound and all.
            s.tuned = (0, 0);
            tune(api, s);
            r
        }
        // The signal here, dBm + 160.
        b"ZR" if asked => r.s(b"ZR").n((api.read_rssi)().min(255) as u32, 3),
        b"PS" if asked => r.s(b"PS1"),
        b"AI" if asked => r.s(b"AI0"),
        b"AI" if rest == b"0" => r,
        _ => return false,
    };
    true
}

fn sweep(api: &Api, start: u32, step: u32, count: u32) {
    let wide = step >= 20_000;
    (api.set_af_out)(false);
    port::send(b"ZS");
    for i in 0..count {
        let hz = start + i * step;
        // Nothing receives between the two ranges.
        let mut v = 0;
        if tunable(hz) {
            (api.retune_rx)(hz, wide);
            let t = (api.uptime_100us)();
            while (api.uptime_100us)().wrapping_sub(t) < SETTLE {}
            v = (api.read_rssi)().min(255);
        }
        let hex = |n: u16| b"0123456789ABCDEF"[n as usize & 15];
        port::send(&[hex(v >> 4), hex(v)]);
    }
    port::send(b";");
}

// ---- the screen ----

fn text(api: &Api, x: i16, y: i16, s: &[u8], fg: u16, font: u8) {
    (api.draw_text)(x, y, s.as_ptr(), s.len() as u16, fg, pal().bg, font);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    s.dirty = false;
    (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
    app_theme::title(api, b"PC CONTROL", b"");
    for (i, &hz) in s.vfo.iter().enumerate() {
        let y = 18 + 20 * i as i16;
        let mut f = [0u8; 16];
        let n = (api.fmt_freq)(hz, f.as_mut_ptr()) as usize;
        let on = i == s.rx || i == s.tx;
        text(api, 8, y + 4, &[b'A' + i as u8], p.dim, 1);
        text(api, 20, y, &f[..n.min(16)], if on { p.text } else { p.dim }, 2);
        let does: &[u8] = match (i == s.rx, i == s.tx) {
            (true, true) => b"RX TX",
            (true, _) => b"RX",
            (_, true) => b"TX",
            _ => b"",
        };
        text(api, if TALL { 104 } else { 112 }, y + 4, &does[..does.len().min(if TALL { 2 } else { 5 })], p.accent, 1);
    }
    let y = 62;
    text(api, 8, y, if s.mode == AM { b"AM" } else { b"FM" }, p.text, 1);
    if s.keyed {
        text(api, 32, y, b"SENDING", p.alert, 1);
    } else if s.linked {
        text(api, 32, y, b"CONNECTED", p.ok, 1);
    } else {
        text(api, 32, y, b"NO COMPUTER YET", p.dim, 1);
    }
    text(api, 8, y + 13, b"KENWOOD TS-480", p.dim, 1);
    text(api, 8, y + 24, b"115200 BAUD", p.dim, 1);
    text(api, 8, H - 26, s.note, p.warn, 1);
    text(api, 8, H - 13, b"MENU", p.accent, 1);
    let (what, color): (&[u8], u16) = if s.allowed { (b"PC MAY SEND", p.alert) } else { (b"PC CAN'T SEND", p.ok) };
    text(api, 38, H - 13, what, color, 1);
}
