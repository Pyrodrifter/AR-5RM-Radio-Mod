//! BAND GUIDE: what is where on VHF and UHF in the USA, with the frequency to try first.
//! It opens at the band of the home screen's frequency. Receive only.

use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const TALL: bool = H > W;

struct Band {
    name: &'static [u8],
    /// In kHz.
    low: u32,
    high: u32,
    /// The frequency to try first, in units of 100 Hz, or 0.
    main: u32,
    what: &'static [u8],
    notes: [&'static [u8]; 2],
}

const fn band(name: &'static [u8], low: u32, high: u32, main: u32, what: &'static [u8], notes: [&'static [u8]; 2]) -> Band {
    Band { name, low, high, main, what, notes }
}

/// Kept to 20 letters a line, the width of the UV-21R's screen.
static BANDS: [Band; 13] = [
    band(b"AIRCRAFT", 118_000, 137_000, 1_215_000, b"EMERGENCY", [b"AM VOICE", b"LISTEN ONLY"]),
    band(b"2 METERS", 144_000, 148_000, 1_465_200, b"CALLING", [b"HAM BAND", b"LICENSE TO SEND"]),
    band(b"APRS", 144_390, 144_390, 1_443_900, b"DATA", [b"HAM POSITION", b"REPORTS"]),
    band(b"SPACE STATION", 145_800, 145_800, 1_458_000, b"DOWNLINK", [b"ISS VOICE AND SSTV", b"WHEN OVERHEAD"]),
    band(b"MURS", 151_820, 154_600, 1_546_000, b"CHANNEL 5", [b"5 CHANNELS 2 W", b"NO LICENSE"]),
    band(b"MARINE", 156_000, 162_025, 1_568_000, b"CHANNEL 16", [b"SHIPS AND HARBORS", b"16 IS FOR DISTRESS"]),
    band(b"RAILROAD", 160_215, 161_565, 0, b"", [b"TRAIN CREWS AND", b"TRACK DETECTORS"]),
    band(b"WEATHER", 162_400, 162_550, 1_625_500, b"WX1", [b"NOAA, ALL DAY", b"7 CHANNELS"]),
    band(b"1.25 METERS", 222_000, 225_000, 2_235_000, b"CALLING", [b"HAM BAND", b"LICENSE TO SEND"]),
    band(b"70 CM", 420_000, 450_000, 4_460_000, b"CALLING", [b"HAM BAND", b"LICENSE TO SEND"]),
    band(b"BUSINESS UHF", 451_000, 462_537, 0, b"", [b"STORES, SCHOOLS,", b"SECURITY"]),
    band(b"FRS AND GMRS", 462_550, 462_725, 4_625_625, b"CHANNEL 1", [b"FAMILY RADIOS", b"GMRS: LICENSE"]),
    band(b"GMRS INPUTS", 467_550, 467_725, 0, b"", [b"INTO REPEATERS, AND", b"FRS 8 TO 14"]),
];

struct State {
    at: usize,
    here: u32,
    playing: bool,
    saved: bool,
    dirty: bool,
}

static mut STATE: State = State { at: 0, here: 0, playing: false, saved: false, dirty: true };

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.here = (api.get_master_freq)() / 1000;
            // The narrowest band that holds it.
            let mut width = u32::MAX;
            for (i, b) in BANDS.iter().enumerate() {
                if (b.low..=b.high).contains(&s.here) && b.high - b.low < width {
                    width = b.high - b.low;
                    s.at = i;
                }
            }
            s.dirty = true;
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => {
            quiet(api, s);
            return to_menu(api, 2);
        }
        AppEvent::Key { id: id @ (KEY_UP | KEY_DOWN), kind: PRESS | REPEAT } => {
            let n = BANDS.len();
            s.at = (s.at + if id == KEY_UP { n - 1 } else { 1 }) % n;
            s.saved = false;
            quiet(api, s);
        }
        AppEvent::Key { id: 5, kind: SINGLE } if BANDS[s.at].main != 0 => {
            if s.playing {
                quiet(api, s);
            } else {
                listen(api, s);
            }
        }
        AppEvent::Key { id: KEY_POUND, kind: SINGLE } if BANDS[s.at].main != 0 => {
            (api.save_master_vfo)(BANDS[s.at].main * 100, 0);
            s.saved = true;
            s.dirty = true;
        }
        AppEvent::Draw if s.dirty => {
            s.dirty = false;
            draw(api, s);
        }
        _ => {}
    }
    AppResult::Continue
}

fn listen(api: &Api, s: &mut State) {
    let hz = BANDS[s.at].main * 100;
    (api.set_modulation)(u8::from(hz < 137_000_000));
    (api.set_bandwidth)(true);
    (api.set_subaudio_rx)(0);
    (api.set_sql_level)((api.settings_get)(0).clamp(1, 9) as u8);
    (api.set_rx_freq)(hz);
    (api.enter_rx)();
    s.playing = true;
    s.dirty = true;
}

fn quiet(api: &Api, s: &mut State) {
    if s.playing {
        (api.set_holds_rx)(false);
        (api.set_af_out)(false);
        (api.set_speaker)(false);
    }
    s.playing = false;
    s.dirty = true;
}

/// Without the zeros at the end that fmt_freq adds, down to three decimals.
fn mhz(api: &Api, x: i16, y: i16, hz: u32, color: u16) -> i16 {
    let mut f = [0u8; 16];
    let mut len = (api.fmt_freq)(hz, f.as_mut_ptr()) as usize;
    while len > 7 && f[len - 1] == b'0' {
        len -= 1;
    }
    text(api, x, y, &f[..len], color, pal().bg, F6);
    x + len as i16 * 6
}

fn draw(api: &Api, s: &State) {
    let p = pal();
    let b = &BANDS[s.at];
    let gap = if TALL { 18 } else { 14 };
    (api.fill_rect)(0, BAR, W as u16, (H - BAR) as u16, p.bg);
    bar(api, b"BAND GUIDE");
    let at = Line::new().n(api, s.at as u32 + 1).s(b"/").n(api, BANDS.len() as u32);
    text_right(api, W - 4, 2, at.as_bytes(), p.dim, p.card, F6);
    let mut y = BAR + 4;
    text(api, 6, y, b.name, p.accent, p.bg, F9);
    y += 20;
    let x = mhz(api, 6, y, b.low * 1000, p.text);
    if b.high != b.low {
        text(api, x, y, b"-", p.dim, p.bg, F6);
        mhz(api, x + 6, y, b.high * 1000, p.text);
    }
    if (b.low..=b.high).contains(&s.here) {
        // Beside the numbers there's room for it only on the wide screen.
        let (x, y) = if TALL { (6, H - 38) } else { (W - 34, y) };
        text(api, x, y, if TALL { b"YOU ARE HERE" } else { b"HERE" }, p.ok, p.bg, F6);
    }
    for note in b.notes {
        y += gap;
        text(api, 6, y, note, p.text, p.bg, F6);
    }
    if b.main != 0 {
        y += gap;
        let x = mhz(api, 6, y, b.main * 100, p.warn);
        text(api, x + 6, y, b.what, p.dim, p.bg, F6);
        let hint: &[u8] = match (s.playing, s.saved) {
            (_, true) => b"ON THE HOME SCREEN",
            (true, _) => b"PLAYING   5 STOPS",
            _ => b"5 LISTEN  # TO HOME",
        };
        text(api, 6, H - 12, hint, if s.playing || s.saved { p.ok } else { p.dim }, p.bg, F6);
    }
}
