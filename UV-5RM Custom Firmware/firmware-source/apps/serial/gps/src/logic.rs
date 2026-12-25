//! GPS: a GPS module on the programming cable's port. Shows where you are, how fast you
//! go and the time, keeps the position for the radio's other apps, and can send it as an
//! APRS packet, once or every few minutes.
//!
//! It tries the usual speeds until sentences with a right checksum come in. Sending needs
//! your call sign from DIGITAL and a second MENU press. Anyone can see such a position.

use app_theme::pal;
use bf5rh_abi::{Api, AppEvent, AppResult};

#[path = "../../../aprs.rs"]
mod aprs;
#[path = "../../../keep.rs"]
mod keep;
#[path = "../../port.rs"]
mod port;
#[path = "../../../station.rs"]
mod station;
#[path = "../../../tones.rs"]
mod tones;
use station::Station;

const SINGLE: u8 = 2;
const POUND: u8 = 11;
const MENU: u8 = 12;
const EXIT: u8 = 13;

const TALL: bool = cfg!(uv21r);
const W: i16 = if TALL { 128 } else { 160 };
const H: i16 = if TALL { 160 } else { 128 };

/// Speeds as parts of the port's own 115200 baud.
static SPEEDS: [(u32, &[u8]); 4] = [(12, b"9600"), (1, b"115200"), (3, b"38400"), (24, b"4800")];
const TRY: u32 = 25_000;
const OLD: u32 = 50_000;
static EVERY: [(u32, &[u8]); 4] = [(0, b"ONCE"), (2, b"EVERY 2 MIN"), (5, b"EVERY 5 MIN"), (10, b"EVERY 10 MIN")];
/// Where the settings keep the observer's latitude and longitude.
const SETTINGS_AT: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Where,
    Confirm,
    Sending,
}

struct State {
    page: Page,
    station: Station,
    divider: u32,
    speed: usize,
    /// When the last good sentence came, or the last change of speed.
    since: u32,
    heard: bool,
    line: [u8; 90],
    len: usize,
    /// When the last fix came, and it: ten-thousandths of a minute, north and east.
    fixed: Option<u32>,
    lat: i32,
    lon: i32,
    /// Tenths of a knot, degrees, meters.
    speed_kn: u32,
    course: u32,
    alt: i32,
    sats: u32,
    time: [u8; 6],
    every: usize,
    due: u32,
    sent: u32,
    note: &'static [u8],
    bad: bool,
    drawn: u32,
    full: bool,
    dirty: bool,
}

static mut STATE: State = State {
    page: Page::Where,
    station: Station::new(),
    divider: 0,
    speed: 0,
    since: 0,
    heard: false,
    line: [0; 90],
    len: 0,
    fixed: None,
    lat: 0,
    lon: 0,
    speed_kn: 0,
    course: 0,
    alt: 0,
    sats: 0,
    time: [b'-'; 6],
    every: 0,
    due: 0,
    sent: 0,
    note: b"",
    bad: false,
    drawn: 0,
    full: true,
    dirty: true,
};

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            s.station.load(api);
            s.divider = port::divider();
            if !port::ready(api) {
                say(s, b"NEEDS NEWER FIRMWARE", true);
            }
            speed(api, s, 0);
            tones::listen(api);
            (api.set_backlight_hold)(true);
        }
        AppEvent::Key { id, kind: SINGLE } => return key(api, s, id),
        AppEvent::Tick { .. } => tick(api, s),
        AppEvent::Draw => draw(api, s),
        AppEvent::Leave => leave(api, s),
        _ => {}
    }
    AppResult::Continue
}

fn leave(api: &Api, s: &State) {
    port::set_divider(s.divider);
    (api.set_backlight_hold)(false);
}

fn speed(api: &Api, s: &mut State, i: usize) {
    s.speed = i;
    s.since = (api.uptime_100us)();
    s.heard = false;
    s.len = 0;
    port::set_divider(s.divider * SPEEDS[i].0);
    s.dirty = true;
}

fn say(s: &mut State, note: &'static [u8], bad: bool) {
    // `beacon` says why it waits on every tick, which must not draw the screen each time.
    if s.note == note && s.bad == bad && !s.full {
        return;
    }
    s.note = note;
    s.bad = bad;
    s.dirty = true;
}

fn on_ham_band(hz: u32) -> bool {
    matches!(hz, 144_000_000..=148_000_000 | 222_000_000..=225_000_000 | 420_000_000..=450_000_000)
}

fn key(api: &Api, s: &mut State, id: u8) -> AppResult {
    match (s.page, id) {
        (Page::Sending, _) => {
            s.page = Page::Where;
            say(s, b"STOPPED", false);
        }
        (Page::Where, EXIT) => {
            leave(api, s);
            (api.handoff_write)(&1, 1);
            return AppResult::Chain(0);
        }
        (Page::Where, 1) => {
            if s.fixed.is_none() {
                say(s, b"NO POSITION YET", true);
            } else {
                let good = keep_position(api, s);
                say(s, if good { b"KEPT FOR OTHER APPS" } else { b"COULD NOT SAVE" }, !good);
            }
        }
        (Page::Where, MENU) => {
            if !aprs::fits(s.station.call()) {
                say(s, b"CALL SIGN: SEE DIGITAL", true);
            } else if !on_ham_band((api.get_master_freq)()) {
                say(s, b"HAM BANDS ONLY", true);
            } else {
                s.page = Page::Confirm;
                say(s, b"", false);
            }
        }
        (Page::Confirm, POUND) => s.every = (s.every + 1) % EVERY.len(),
        (Page::Confirm, MENU) => {
            s.page = Page::Sending;
            s.sent = 0;
            s.due = (api.uptime_100us)();
        }
        (Page::Confirm, EXIT) => s.page = Page::Where,
        _ => return AppResult::Continue,
    }
    s.full = true;
    s.dirty = true;
    AppResult::Continue
}

/// Hundred-thousandths of a degree, as SETTINGS and the satellite and sun apps have it.
fn keep_position(api: &Api, s: &State) -> bool {
    let mut b = [0u8; 200];
    if !(api.settings_read)(b.as_mut_ptr(), b.len() as u16) {
        return false;
    }
    b[SETTINGS_AT..SETTINGS_AT + 4].copy_from_slice(&(s.lat / 6).to_le_bytes());
    b[SETTINGS_AT + 4..SETTINGS_AT + 8].copy_from_slice(&(s.lon / 6).to_le_bytes());
    (api.settings_commit)(b.as_ptr(), b.len() as u16)
}

// ---- NMEA ----

fn number(s: &[u8]) -> u32 {
    s.iter().take_while(|c| c.is_ascii_digit()).fold(0u32, |n, c| n.wrapping_mul(10).wrapping_add((c - b'0') as u32))
}

/// The number before the point, and this many digits after it.
fn decimal(s: &[u8], places: usize) -> u32 {
    let point = s.iter().position(|&c| c == b'.').unwrap_or(s.len());
    let mut v = number(&s[..point]);
    for i in 0..places {
        v = v.wrapping_mul(10).wrapping_add(s.get(point + 1 + i).filter(|c| c.is_ascii_digit()).map_or(0, |c| (c - b'0') as u32));
    }
    v
}

/// 4041.3520 is 40 degrees and 41.3520 minutes.
fn angle(s: &[u8], side: &[u8]) -> Option<i32> {
    let v = decimal(s, 4);
    let (deg, min) = (v / 1_000_000, v % 1_000_000);
    let most = if matches!(side, b"N" | b"S") { 90 } else { 180 };
    if s.is_empty() || min >= 600_000 || deg * 600_000 + min > most * 600_000 {
        return None;
    }
    let v = (deg * 600_000 + min) as i32;
    match side {
        b"N" | b"E" => Some(v),
        b"S" | b"W" => Some(-v),
        _ => None,
    }
}

fn sentence(s: &mut State, now: u32) {
    let line = s.line;
    let line = &line[..s.len];
    // GPRMC,...*5A: the checksum is the XOR of all that comes before the star.
    let Some(star) = line.iter().position(|&c| c == b'*') else { return };
    let hex = |c: Option<&u8>| c.and_then(|&c| (c as char).to_digit(16)).unwrap_or(99);
    if line[..star].iter().fold(0, |x, c| x ^ c) as u32 != hex(line.get(star + 1)) * 16 + hex(line.get(star + 2)) {
        return;
    }
    s.heard = true;
    s.since = now;
    let mut f = [&b""[..]; 14];
    for (slot, part) in f.iter_mut().zip(line[..star].split(|&c| c == b',')) {
        *slot = part;
    }
    // Whatever the system: GP for GPS, GN for several together.
    let place = match f[0].get(2..) {
        Some(b"RMC") => {
            if f[1].len() >= 6 {
                s.time.copy_from_slice(&f[1][..6]);
            }
            if f[2] != b"A" {
                s.fixed = None;
                return;
            }
            s.speed_kn = decimal(f[7], 1);
            s.course = number(f[8]) % 360;
            &f[3..7]
        }
        Some(b"GGA") => {
            s.sats = number(f[7]);
            if number(f[6]) == 0 {
                return;
            }
            let below = f[9].first() == Some(&b'-');
            let alt = number(&f[9][usize::from(below)..]) as i32;
            s.alt = if below { -alt } else { alt };
            &f[2..6]
        }
        _ => return,
    };
    if let (Some(lat), Some(lon)) = (angle(place[0], place[1]), angle(place[2], place[3])) {
        s.lat = lat;
        s.lon = lon;
        s.fixed = Some(now);
    }
}

fn tick(api: &Api, s: &mut State) {
    let now = (api.uptime_100us)();
    while let Some(b) = port::byte(api) {
        match b {
            b'$' => s.len = 0,
            b'\r' | b'\n' => {
                sentence(s, now);
                s.len = 0;
            }
            _ if s.len < s.line.len() => {
                s.line[s.len] = b;
                s.len += 1;
            }
            _ => {}
        }
    }
    if now.wrapping_sub(s.since) > TRY {
        speed(api, s, (s.speed + 1) % SPEEDS.len());
    }
    if s.fixed.is_some_and(|t| now.wrapping_sub(t) > OLD) {
        s.fixed = None;
    }
    // Twice a second is enough for the eye.
    if now.wrapping_sub(s.drawn) > 5_000 {
        s.dirty = true;
    }
    if s.page == Page::Sending && now.wrapping_sub(s.due) as i32 >= 0 && !s.full {
        beacon(api, s);
    }
}

fn beacon(api: &Api, s: &mut State) {
    if s.fixed.is_none() {
        return say(s, b"WAITING FOR A FIX", true);
    }
    if (api.squelch_open)() {
        return say(s, b"CHANNEL IN USE", true);
    }
    say(s, b"SENDING", true);
    draw(api, s);
    let mut f = aprs::Frame::begin(s.station.call());
    f.position(s.lat, s.lon);
    // North is 360: 000 means that the course isn't known.
    f.digits(if s.course == 0 && s.speed_kn > 9 { 360 } else { s.course }, 3);
    f.put(b"/");
    f.digits(s.speed_kn / 10, 3);
    if s.alt >= 0 {
        f.put(b"/A=");
        f.digits(s.alt as u32 * 3281 / 1000, 6);
    }
    f.put(s.station.message());
    let result = tones::Air::open(api, tones::word(12_000)).map(|mut air| {
        // The module's data moves the PTT pin, so that can't stop it. It takes a second.
        air.watch = false;
        let going = aprs::send(&mut air, &mut f, |_, _| {});
        air.finish(going)
    });
    (api.set_backlight_hold)(true);
    s.sent += 1;
    let every = EVERY[s.every].0;
    s.due = (api.uptime_100us)().wrapping_add(every * 600_000);
    if result.is_none() || every == 0 {
        s.page = Page::Where;
        s.full = true;
    }
    match result {
        None => say(s, b"TX PROHIBITED", true),
        _ => say(s, b"POSITION SENT", false),
    }
}

// ---- the screen ----

struct Text {
    b: [u8; 24],
    n: usize,
}

impl Text {
    fn new(s: &[u8]) -> Text {
        Text { b: [b' '; 24], n: 0 }.s(s)
    }
    fn s(mut self, s: &[u8]) -> Text {
        let n = s.len().min(24 - self.n);
        self.b[self.n..self.n + n].copy_from_slice(&s[..n]);
        self.n += n;
        self
    }
    fn n(self, v: u32, digits: u32) -> Text {
        let mut t = self;
        let mut show = false;
        for i in (0..7).rev() {
            let d = v / 10u32.pow(i) % 10;
            show |= d != 0 || i < digits;
            if show {
                t = t.s(&[b'0' + d as u8]);
            }
        }
        t
    }
    fn angle(self, v: i32, signs: &[u8; 2]) -> Text {
        let a = v.unsigned_abs();
        self.n(a / 600_000, 1).s(b".").n(a % 600_000 / 6, 5).s(b" ").s(&signs[usize::from(v < 0)..][..1])
    }
}

/// Fills the rest of the line, so that a shorter text covers a longer one.
fn line(api: &Api, y: i16, t: Text, fg: u16) {
    let room = (W as usize - 8) / 6;
    (api.draw_text)(8, y, t.b.as_ptr(), room.min(24) as u16, fg, pal().bg, 1);
}

fn grid(s: &State) -> [u8; 6] {
    let lon = (s.lon + 180 * 600_000).clamp(0, 360 * 600_000 - 1) as u32;
    let lat = (s.lat + 90 * 600_000).clamp(0, 180 * 600_000 - 1) as u32;
    [
        b'A' + (lon / 12_000_000) as u8,
        b'A' + (lat / 6_000_000) as u8,
        b'0' + (lon % 12_000_000 / 1_200_000) as u8,
        b'0' + (lat % 6_000_000 / 600_000) as u8,
        b'A' + (lon % 1_200_000 / 50_000) as u8,
        b'A' + (lat % 600_000 / 25_000) as u8,
    ]
}

fn draw(api: &Api, s: &mut State) {
    if !s.dirty {
        return;
    }
    let p = pal();
    s.dirty = false;
    s.drawn = (api.uptime_100us)();
    if core::mem::replace(&mut s.full, false) {
        (api.fill_rect)(0, 0, W as u16, H as u16, p.bg);
        app_theme::title(api, b"GPS", b"");
    }
    if s.page == Page::Confirm {
        line(api, 18, Text::new(b"SEND YOUR POSITION?"), p.warn);
        line(api, 32, Text::new(b"AS ").s(s.station.call()).s(b"-7 BY APRS"), p.text);
        let mut f = [0u8; 16];
        let n = (api.fmt_freq)((api.get_master_freq)(), f.as_mut_ptr()) as usize;
        line(api, 44, Text::new(b"ON ").s(&f[..n.min(16)]), p.text);
        line(api, 56, Text::new(EVERY[s.every].1), p.accent);
        line(api, 70, Text::new(b"ANYONE CAN SEE IT"), p.warn);
        line(api, H - 24, Text::new(b"# HOW OFTEN"), p.dim);
        line(api, H - 12, Text::new(b"MENU SEND"), p.alert);
        return;
    }
    let fix = s.fixed.is_some();
    let color = if fix { p.text } else { p.dim };
    if fix || s.lat != 0 {
        line(api, 17, Text::new(b"").angle(s.lat, b"NS"), color);
        line(api, 28, Text::new(b"").angle(s.lon, b"EW"), color);
        line(api, 41, Text::new(b"GRID ").s(&grid(s)), if fix { p.accent } else { p.dim });
    } else {
        line(api, 17, Text::new(if s.heard { b"LOOKING FOR THE SKY" } else { b"NO GPS HEARD YET" }), p.warn);
        line(api, 28, Text::new(b"TRYING ").s(SPEEDS[s.speed].1), p.dim);
    }
    // Knots to miles and kilometers an hour.
    line(api, 53, Text::new(b"").n(s.speed_kn * 1151 / 10_000, 1).s(b" MPH ").n(s.speed_kn * 1852 / 10_000, 1).s(b" KM/H"), color);
    let up = Text::new(b"").s(if s.alt < 0 { b"-" } else { b"" }).n(s.alt.unsigned_abs(), 1).s(b" M ");
    line(api, 64, up.n(s.course, 3).s(b" DEG"), color);
    let t = &s.time;
    line(api, 75, Text::new(b"").s(&t[..2]).s(b":").s(&t[2..4]).s(b":").s(&t[4..]).s(b" UTC ").n(s.sats, 1).s(b" SATS"), if s.heard { p.ok } else { p.dim });
    line(api, 88, Text::new(s.note), if s.bad { p.warn } else { p.ok });
    if s.page == Page::Sending {
        let left = (s.due.wrapping_sub(s.drawn) as i32).max(0) as u32 / 10_000;
        line(api, H - 24, Text::new(b"SENT ").n(s.sent, 1).s(b" NEXT ").n(left, 1).s(b" S"), p.alert);
        line(api, H - 12, Text::new(b"ANY KEY STOPS"), p.accent);
    } else {
        line(api, H - 24, Text::new(b"1 KEEP POSITION"), p.dim);
        line(api, H - 12, Text::new(b"MENU SEND BY APRS"), p.accent);
    }
}
