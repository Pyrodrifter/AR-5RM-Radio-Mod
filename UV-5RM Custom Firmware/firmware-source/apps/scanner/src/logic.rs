//! SCANNER: goes through the channels of a radio service in the USA and stops where someone
//! is talking. It hops fast by signal strength, like BAND SWEEP, then opens a channel
//! properly and plays it only if the squelch opens too. Receive only.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

/// Time on a channel while hopping, as in BAND SWEEP.
const DWELL: u32 = 30;
/// How long one call may hop for, so the keys stay quick.
const BUDGET: u32 = 300;
const MARGIN: u16 = 16;
const FIRST_FLOOR: u16 = 70;
/// 200 ms for the receiver after opening a channel.
const SETTLE: u32 = 2_000;
const CONFIRM: u32 = 800;
const HANG: u32 = 20_000;
/// A signal that doesn't open the squelch is passed over this many times.
const SKIP_PASSES: u8 = 20;
const MOST: usize = 91;
const HEARD: usize = 4;
const LIST_Y: i16 = 66;

pub const SERVICES: [(&[u8], usize); 6] =
    [(b"MARINE", 43), (b"RAILROAD", 91), (b"AIRCRAFT", 20), (b"FRS GMRS", 22), (b"MURS", 5), (b"BUSINESS", 8)];

/// Marine channels in the USA. 100 is added where only the ship's half is used, which
/// has an A after its number, and 200 where the shore station is the one to hear.
static MARINE: [u8; 43] = [
    16, 9, 13, 122, 101, 105, 6, 107, 8, 10, 11, 12, 14, 15, 17, 118, 119, 120, 121, 123, 224, 225, 226, 227, 228, 163,
    165, 166, 67, 68, 69, 71, 72, 73, 74, 77, 178, 179, 180, 181, 182, 183, 188,
];

/// In kHz, with who to expect there.
static AIR: [(u32, &[u8]); 20] = [
    (121_500, b"EMERGENCY"),
    (122_800, b"UNICOM"),
    (122_900, b"MULTICOM"),
    (123_000, b"UNICOM"),
    (122_700, b"UNICOM"),
    (122_725, b"UNICOM"),
    (122_750, b"AIR TO AIR"),
    (122_950, b"UNICOM"),
    (122_975, b"UNICOM"),
    (123_025, b"HELICOPTERS"),
    (123_050, b"UNICOM"),
    (123_075, b"UNICOM"),
    (123_100, b"SEARCH, RESCUE"),
    (123_450, b"AIR TO AIR"),
    (122_200, b"FLIGHT SERVICE"),
    (121_600, b"GROUND"),
    (121_700, b"GROUND"),
    (121_800, b"GROUND"),
    (121_900, b"GROUND"),
    (123_300, b"TRAINING"),
];
static MURS: [u32; 5] = [151_820, 151_880, 151_940, 154_570, 154_600];
static BUSINESS: [(u32, &[u8]); 8] = [
    (151_625, b"RED DOT"),
    (151_955, b"PURPLE DOT"),
    (464_500, b"BROWN DOT"),
    (464_550, b"YELLOW DOT"),
    (467_850, b"SILVER STAR"),
    (467_875, b"GOLD STAR"),
    (467_900, b"RED STAR"),
    (467_925, b"BLUE STAR"),
];

pub fn count(service: usize) -> usize {
    SERVICES[service].1
}

/// A channel's frequency in Hz, its name and what it's for.
#[inline(never)]
pub fn channel(api: &Api, service: usize, i: usize) -> (u32, Line, &'static [u8]) {
    let ch = Line::new().s(b"CH ");
    match service {
        0 => {
            let (kind, n) = (MARINE[i] / 100, MARINE[i] as u32 % 100);
            // Two rows of channels 50 kHz apart, one between the other.
            let ship = if n < 60 { 156_050 + (n - 1) * 50 } else { 156_025 + (n - 60) * 50 };
            let what: &[u8] = match n {
                16 => b"DISTRESS",
                9 => b"CALLING",
                13 => b"BRIDGE TO BRIDGE",
                22 => b"COAST GUARD",
                6 => b"SHIP SAFETY",
                12 | 14 | 20 | 65 | 66 | 73 | 74 => b"PORT OPERATIONS",
                68 | 69 | 71 | 72 | 78 => b"PLEASURE BOATS",
                24..=28 => b"SHORE STATION",
                21 | 23 | 81 | 83 => b"COAST GUARD",
                _ => b"SHIPS",
            };
            let hz = (ship + if kind == 2 { 4_600 } else { 0 }) * 1000;
            (hz, ch.n(api, n).s(if kind == 1 { b"A" } else { b"" }), what)
        }
        1 => (160_110_000 + 15_000 * (i as u32 + 7), Line::new().s(b"AAR ").n(api, i as u32 + 7), b"TRAINS"),
        3 => {
            let i = i as u32;
            let khz10 = match i {
                0..=6 => 46_256_250 + i * 2_500,
                7..=13 => 46_756_250 + (i - 7) * 2_500,
                _ => 46_255_000 + (i - 14) * 2_500,
            };
            (khz10 * 10, ch.n(api, i + 1), if i < 14 { b"FAMILY RADIOS" } else { b"GMRS, REPEATERS" })
        }
        4 => (MURS[i] * 1000, ch.n(api, i as u32 + 1), b"NO LICENSE"),
        _ => {
            let (khz, what) = if service == 2 { AIR[i] } else { BUSINESS[i] };
            let name = if service == 2 { Line::new().s(b"AM") } else { Line::new().s(b"ITINERANT") };
            (khz * 1000, name, what)
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Hop,
    Settle,
    Probe,
    Play,
}

struct State {
    phase: Phase,
    service: usize,
    at: usize,
    timer: u32,
    open: u32,
    floor: u16,
    lowest: u16,
    level: u16,
    /// Passes left to skip each channel; 255 is until * is pressed.
    skip: [u8; MOST],
    hold: bool,
    /// The last channels heard, newest first, and how many there are.
    heard: [u8; HEARD],
    heards: usize,
    full: bool,
    head: bool,
    list: bool,
    meter: bool,
    shown: u32,
}

const EMPTY: State = State {
    phase: Phase::Hop,
    service: 0,
    at: 0,
    timer: 0,
    open: 0,
    floor: FIRST_FLOOR,
    lowest: u16::MAX,
    level: 0,
    skip: [0; MOST],
    hold: false,
    heard: [0; HEARD],
    heards: 0,
    full: true,
    head: true,
    list: true,
    meter: false,
    shown: 0,
};

static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            #[cfg(not(target_os = "none"))]
            {
                *s = EMPTY;
            }
            choose(api, s, 0);
            (api.set_backlight_hold)(true);
        }
        AppEvent::Leave => {
            stop(api);
            (api.set_backlight_hold)(false);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind } if kind == SINGLE || (kind == REPEAT && matches!(id, KEY_UP | KEY_DOWN)) => key(api, s, id),
        AppEvent::Tick { dt_100us } => tick(api, s, dt_100us),
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

#[inline(never)]
fn stop(api: &Api) {
    (api.set_agc_fix)(-1);
    (api.set_holds_rx)(false);
    (api.set_af_out)(false);
    (api.set_speaker)(false);
}

fn choose(api: &Api, s: &mut State, service: usize) {
    s.service = service;
    s.at = 0;
    s.floor = FIRST_FLOOR;
    s.lowest = u16::MAX;
    s.skip = [0; MOST];
    s.heards = 0;
    s.full = true;
    hop(api, s);
}

/// Silent and with a fixed gain, so that levels compare from one channel to the next.
#[inline(never)]
fn hop(api: &Api, s: &mut State) {
    (api.set_modulation)(0);
    (api.set_bandwidth)(false);
    (api.set_subaudio_rx)(0);
    (api.set_rx_freq)(channel(api, s.service, s.at).0);
    (api.enter_rx)();
    stop(api);
    (api.set_agc_fix)(0);
    s.phase = Phase::Hop;
    s.hold = false;
    s.head = true;
}

#[inline(never)]
fn listen(api: &Api, s: &mut State) {
    (api.set_agc_fix)(-1);
    (api.set_modulation)(u8::from(s.service == 2));
    // Boats and airplanes use wide channels, the rest narrow ones.
    (api.set_bandwidth)(matches!(s.service, 0 | 2));
    (api.set_subaudio_rx)(0);
    (api.set_sql_level)((api.settings_get)(0).clamp(1, 9) as u8);
    (api.set_rx_freq)(channel(api, s.service, s.at).0);
    (api.enter_rx)();
    s.phase = Phase::Settle;
    s.timer = 0;
    s.open = 0;
    s.head = true;
}

fn next(s: &mut State) {
    s.at += 1;
    if s.at == count(s.service) {
        s.at = 0;
        // The quietest channel of a pass is about as low as the noise gets.
        if s.lowest != u16::MAX {
            s.floor = s.lowest;
        }
        s.lowest = u16::MAX;
        for left in &mut s.skip {
            if (1..255).contains(left) {
                *left -= 1;
            }
        }
    }
}

#[inline(never)]
fn measure(api: &Api, hz: u32) -> u16 {
    (api.retune_rx)(hz, false);
    let from = (api.uptime_100us)();
    while (api.uptime_100us)().wrapping_sub(from) < DWELL {}
    (api.read_rssi)()
}

/// Strong signals show on the channels beside theirs too, so this goes to the best of them.
fn strongest(api: &Api, s: &mut State, hz: u32, mut best: u16) {
    for i in 0..count(s.service) {
        let near = channel(api, s.service, i).0;
        if near != hz && near.abs_diff(hz) <= 30_000 && s.skip[i] == 0 {
            let level = measure(api, near);
            if level > best {
                (best, s.at) = (level, i);
            }
        }
    }
}

fn sweep(api: &Api, s: &mut State) {
    let start = (api.uptime_100us)();
    for _ in 0..count(s.service) {
        next(s);
        if s.skip[s.at] == 0 {
            let hz = channel(api, s.service, s.at).0;
            let level = measure(api, hz);
            s.lowest = s.lowest.min(level);
            if level >= s.floor + MARGIN {
                strongest(api, s, hz, level);
                listen(api, s);
                return;
            }
        }
        if (api.uptime_100us)().wrapping_sub(start) >= BUDGET {
            break;
        }
    }
}

fn tick(api: &Api, s: &mut State, dt: u32) {
    s.timer = s.timer.saturating_add(dt);
    s.shown = s.shown.saturating_add(dt);
    if s.shown >= 1_500 {
        s.shown = 0;
        s.meter = true;
    }
    match s.phase {
        Phase::Hop => return sweep(api, s),
        Phase::Settle => {
            if s.timer >= SETTLE {
                s.phase = Phase::Probe;
                s.timer = 0;
            }
            return;
        }
        _ => {}
    }
    s.level = (api.read_rssi)();
    if (api.squelch_open)() {
        s.open += dt;
        s.timer = 0;
        if s.phase == Phase::Probe && s.open >= CONFIRM {
            s.phase = Phase::Play;
            s.head = true;
            let at = s.at as u8;
            // Moves to the top if it's in the list already.
            let from = s.heard[..s.heards].iter().position(|&h| h == at).unwrap_or(s.heards.min(HEARD - 1));
            // Swaps, because copy_within brings in 1.4 KB of memmove.
            for i in (0..from).rev() {
                s.heard.swap(i, i + 1);
            }
            s.heard[0] = at;
            s.heards = s.heards.max(from + 1);
            s.list = true;
        }
    } else if !s.hold {
        if s.phase == Phase::Probe {
            s.skip[s.at] = SKIP_PASSES;
            hop(api, s);
        } else if s.timer >= HANG {
            hop(api, s);
        }
    }
}

fn key(api: &Api, s: &mut State, id: u8) {
    let n = SERVICES.len();
    match id {
        KEY_MENU => choose(api, s, (s.service + 1) % n),
        1..=6 => choose(api, s, id as usize - 1),
        // Step by hand, and stay there.
        KEY_UP | KEY_DOWN => {
            let n = count(s.service);
            s.at = (s.at + if id == KEY_UP { n - 1 } else { 1 }) % n;
            listen(api, s);
            s.hold = true;
        }
        0 if s.hold || s.phase == Phase::Hop => {
            if s.hold { hop(api, s) } else { listen(api, s); s.hold = true }
        }
        0 => {
            s.hold = true;
            s.head = true;
        }
        KEY_POUND if s.phase != Phase::Hop => {
            s.skip[s.at] = 255;
            hop(api, s);
        }
        KEY_STAR => {
            s.skip = [0; MOST];
            s.head = true;
        }
        _ => {}
    }
}

#[inline(never)]
fn mhz(api: &Api, x: i16, y: i16, hz: u32, color: u16, bg: u16) {
    let mut f = [0u8; 16];
    let len = ((api.fmt_freq)(hz, f.as_mut_ptr()) as usize).min(8);
    text(api, x, y, &f[..len], color, bg, F6);
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"SCANNER", SERVICES[s.service].0);
        text(api, 8, H - 11, b"MENU NEXT 0 HOLD # SKIP", p.dim, p.bg, F6);
        s.head = true;
        s.list = true;
    }
    if core::mem::replace(&mut s.head, false) {
        let bg = app_theme::row(api, 17, 44, s.phase == Phase::Play || s.hold);
        if s.phase == Phase::Hop {
            text(api, 8, 22, b"LISTENING", p.dim, bg, F9);
            let n = Line::new().n(api, count(s.service) as u32).s(b" CHANNELS");
            text(api, 8, 46, n.as_bytes(), p.dim, bg, F6);
            let skipped = s.skip.iter().filter(|&&k| k == 255).count() as u32;
            if skipped > 0 {
                let n = Line::new().n(api, skipped).s(b" SKIPPED");
                text_right(api, 152, 46, n.as_bytes(), p.dim, bg, F6);
            }
        } else {
            let (hz, name, what) = channel(api, s.service, s.at);
            text(api, 8, 20, name.as_bytes(), p.text, bg, F9);
            mhz(api, 104, 24, hz, p.accent, bg);
            text(api, 8, 38, what, p.dim, bg, F6);
            if s.hold {
                text_right(api, 152, 38, b"HOLD", p.warn, bg, F6);
            }
        }
        s.meter = true;
    }
    if core::mem::replace(&mut s.meter, false) && s.phase != Phase::Hop {
        // From the noise up to 50 dB over it.
        let over = s.level.saturating_sub(s.floor).min(100);
        let len = over * 144 / 100;
        (api.fill_rect)(8, 51, len, 6, if s.phase == Phase::Play { p.ok } else { p.accent });
        (api.fill_rect)(8 + len as i16, 51, 144 - len, 6, p.card_hi);
    }
    if core::mem::replace(&mut s.list, false) {
        (api.fill_rect)(0, LIST_Y, W as u16, 48, p.bg);
        if s.heards == 0 {
            text(api, 8, LIST_Y + 2, b"NOTHING HEARD YET", p.dim, p.bg, F6);
        }
        for i in 0..s.heards {
            let (hz, name, what) = channel(api, s.service, s.heard[i] as usize);
            let y = LIST_Y + 2 + i as i16 * 11;
            // Where channels have no number, what it's for says more.
            let name = if matches!(s.service, 2 | 5) { what } else { name.as_bytes() };
            text(api, 8, y, name, if i == 0 { p.text } else { p.dim }, p.bg, F6);
            mhz(api, 104, y, hz, if i == 0 { p.accent } else { p.dim }, p.bg);
        }
    }
}
