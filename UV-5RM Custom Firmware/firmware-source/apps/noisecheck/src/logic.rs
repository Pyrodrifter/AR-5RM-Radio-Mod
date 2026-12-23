//! NOISE CHECK: how much noise there is on six bands, all the time, to find a quiet place
//! for an antenna or the gadget that makes the noise. MENU remembers the readings, and from
//! then on it shows the change. Receive only.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

/// Time on a frequency before reading it, as in BAND SWEEP.
const DWELL: u32 = 30;
const N: usize = 6;
/// Readings in a band. The quieter ones are noise; the louder ones may be someone talking.
const POINTS: usize = 16;
const ROW_Y: i16 = 17;
const ROW_H: i16 = 15;
const BAR_X: i16 = 58;
const BAR_W: u16 = 64;
/// -140 dBm, in the half dB steps the radio reads in.
const RAW_MIN: u16 = 40;
const RAW_SPAN: u16 = 80;

/// Name, first frequency and step, in kHz. The steps miss the usual channels.
static BANDS: [(&[u8], u32, u32); N] = [
    (b"AIR", 118_310, 1_110),
    (b"2 M", 144_110, 237),
    (b"MARINE", 156_060, 313),
    (b"1.25 M", 222_110, 173),
    (b"70 CM", 420_310, 1_810),
    (b"GMRS", 462_530, 332),
];

struct State {
    band: usize,
    point: usize,
    read: [u16; POINTS],
    /// Eight times the noise in each band, so it can move smoothly, or 0 before the first.
    noise: [u16; N],
    base: Option<[u16; N]>,
    full: bool,
    rows: u8,
}

const EMPTY: State =
    State { band: 0, point: 0, read: [0; POINTS], noise: [0; N], base: None, full: true, rows: 0 };

static mut STATE: State = EMPTY;

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            #[cfg(not(target_os = "none"))]
            {
                *s = EMPTY;
            }
            s.full = true;
            (api.set_modulation)(0);
            (api.set_bandwidth)(true);
            (api.set_subaudio_rx)(0);
            (api.set_rx_freq)(BANDS[0].1 * 1000);
            (api.enter_rx)();
            quiet(api);
            // A fixed gain, or the numbers would follow the gain and not the noise.
            (api.set_agc_fix)(0);
            (api.set_backlight_hold)(true);
        }
        AppEvent::Leave => {
            (api.set_agc_fix)(-1);
            quiet(api);
            (api.set_backlight_hold)(false);
        }
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id: KEY_MENU | 5, kind: SINGLE } if s.noise[N - 1] != 0 => {
            s.base = if s.base.is_some() { None } else { Some(s.noise) };
            s.full = true;
        }
        AppEvent::Tick { .. } => measure(api, s),
        AppEvent::Draw => draw(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn quiet(api: &Api) {
    (api.set_holds_rx)(false);
    (api.set_af_out)(false);
    (api.set_speaker)(false);
}

/// Four readings a call, about 15 ms.
fn measure(api: &Api, s: &mut State) {
    let (_, first, step) = BANDS[s.band];
    for _ in 0..4 {
        (api.retune_rx)((first + step * s.point as u32) * 1000, true);
        let from = (api.uptime_100us)();
        while (api.uptime_100us)().wrapping_sub(from) < DWELL {}
        // Kept in order, quietest first.
        let level = (api.read_rssi)();
        let mut i = s.point;
        while i > 0 && s.read[i - 1] > level {
            s.read[i] = s.read[i - 1];
            i -= 1;
        }
        s.read[i] = level;
        s.point += 1;
    }
    if s.point == POINTS {
        s.point = 0;
        let now = s.read[2] + s.read[3] + s.read[4] + s.read[5];
        let noise = &mut s.noise[s.band];
        *noise = if *noise == 0 { now * 2 } else { *noise - *noise / 2 + now };
        s.rows |= 1 << s.band;
        s.band = (s.band + 1) % N;
    }
}

fn draw(api: &Api, s: &mut State) {
    let p = pal();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        title(api, b"NOISE CHECK", if s.base.is_some() { b"CHANGE" } else { b"DBM" });
        for (i, band) in BANDS.iter().enumerate() {
            text(api, 8, ROW_Y + 3 + i as i16 * ROW_H, band.0, p.text, p.bg, F6);
        }
        let hint: &[u8] = if s.base.is_some() { b"MENU BACK TO LEVELS" } else { b"MENU SHOW THE CHANGE" };
        text(api, 8, H - 11, hint, p.dim, p.bg, F6);
        s.rows = u8::MAX;
    }
    for i in 0..N {
        if s.rows & 1 << i == 0 || s.noise[i] == 0 {
            continue;
        }
        let y = ROW_Y + i as i16 * ROW_H;
        let raw = s.noise[i] / 8;
        let len = (raw.clamp(RAW_MIN, RAW_MIN + RAW_SPAN) - RAW_MIN) * BAR_W / RAW_SPAN;
        let (line, color) = match s.base {
            None => (Line::new().s(b"-").n(api, 160u32.saturating_sub(raw as u32 / 2)), p.accent),
            Some(base) => {
                // Sixteenths of a dB, to the nearest dB.
                let up = s.noise[i] >= base[i];
                let db = (s.noise[i].abs_diff(base[i]) as u32 + 8) / 16;
                let sign: &[u8] = if db == 0 { b"" } else if up { b"+" } else { b"-" };
                let color = if db < 3 { p.dim } else if up { p.alert } else { p.ok };
                (Line::new().s(sign).n(api, db).s(b"DB"), color)
            }
        };
        (api.fill_rect)(BAR_X, y + 4, len, 7, color);
        (api.fill_rect)(BAR_X + len as i16, y + 4, BAR_W - len, 7, p.card_hi);
        (api.fill_rect)(W - 34, y + 3, 32, 10, p.bg);
        text_right(api, W - 6, y + 3, line.as_bytes(), p.text, p.bg, F6);
    }
    s.rows = 0;
}
