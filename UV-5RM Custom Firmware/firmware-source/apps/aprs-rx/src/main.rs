#![no_std]
#![no_main]

#[path = "ax25.rs"]
mod ax25;
#[cfg(target_os = "none")]
#[path = "../../rf_bus.rs"]
mod bus;
#[cfg(not(target_os = "none"))]
mod bus {
    // The PC screen emulator has no RF chip.
    pub fn read(_: u8) -> u16 {
        0
    }
    pub fn write(_: u8, _: u16) {}
}

use ax25::{Decoder, Packet};
use bf5rh_abi::{Api, AppEvent, AppResult};

const REGION_2: u32 = 144_390_000;
const R_STATUS: u8 = 0x0C;
const R_IRQ: u8 = 0x02;
const R_IRQ_MASK: u8 = 0x3F;
const R_MODE: u8 = 0x58;
const R_CONTROL: u8 = 0x59;
const R_SYNC: u8 = 0x5A;
const R_CRC: u8 = 0x5C;
const R_LENGTH: u8 = 0x5D;
const R_THRESHOLD: u8 = 0x5E;
const R_FIFO: u8 = 0x5F;
const R_TONE_GAIN: u8 = 0x70;
const R_TONE_1: u8 = 0x71;
const R_TONE_2: u8 = 0x72;
const RX_SYNC: u16 = 1 << 1;
const RX_WORD: u16 = 1 << 12;
const RX_DONE: u16 = 1 << 13;
const RX_CLEAR: u16 = 1 << 14;
const RX_ENABLE: u16 = 1 << 12;
// Leave room for the APRS frame limit, HDLC bit stuffing and surplus flags.
const CAPTURE_BYTES: u16 = 448;
const CAPTURE_LENGTH: u16 =
    ((CAPTURE_BYTES - 1) & 0xFF) << 8 | ((CAPTURE_BYTES - 1) >> 8) << 5;
const KEY_EXIT: u8 = 13;
const KEY_UP: u8 = 14;
const KEY_DOWN: u8 = 15;
const KEY_SINGLE: u8 = 2;
const KEY_LONG: u8 = 3;
const SAVED: [u8; 10] = [
    R_IRQ_MASK, R_MODE, R_CONTROL, R_SYNC, R_CRC, R_LENGTH, R_THRESHOLD, R_TONE_GAIN,
    R_TONE_1, R_TONE_2,
];

struct Display {
    packets: u16,
    syncs: u16,
    source: [u8; 9],
    destination: [u8; 9],
    info: [u8; 256],
    len: usize,
    page: usize,
    dirty: bool,
}

impl Display {
    fn accept(&mut self, packet: Packet<'_>) {
        self.packets = self.packets.saturating_add(1);
        self.source = address(packet.source);
        self.destination = address(packet.destination);
        self.len = packet.info.len();
        for (dst, &src) in self.info.iter_mut().zip(packet.info) {
            *dst = if (b' '..=b'~').contains(&src) { src } else { b'.' };
        }
        self.page = 0;
        self.dirty = true;
    }
}

fn address(raw: &[u8]) -> [u8; 9] {
    let mut result = [b' '; 9];
    let mut len = 0;
    for &byte in &raw[..6] {
        let ch = byte >> 1;
        if ch == b' ' {
            break;
        }
        result[len] = if ch.is_ascii_alphanumeric() { ch } else { b'?' };
        len += 1;
    }
    let ssid = (raw[6] >> 1) & 15;
    if ssid != 0 {
        result[len] = b'-';
        len += 1;
        if ssid >= 10 {
            result[len] = b'1';
            len += 1;
        }
        result[len] = b'0' + ssid % 10;
    }
    result
}

struct State {
    armed: bool,
    registers: [u16; SAVED.len()],
    frequency: u32,
    decoder: Decoder,
    display: Display,
}

static mut STATE: State = State {
    armed: false,
    registers: [0; SAVED.len()],
    frequency: 0,
    decoder: Decoder::new(),
    display: Display {
        packets: 0,
        syncs: 0,
        source: [0; 9],
        destination: [0; 9],
        info: [0; 256],
        len: 0,
        page: 0,
        dirty: false,
    },
};

impl State {
    fn enter(&mut self, api: &Api) {
        self.display.dirty = true;
        // 5RHNRF v0.21 and v0.22 use the FD6818 with ID 0x4819.
        if (api.settings_get)(7) != 0x4819 {
            return;
        }
        self.frequency = REGION_2;
        self.tune(api);
        for (value, reg) in self.registers.iter_mut().zip(SAVED) {
            *value = bus::read(reg);
        }
        // FD6818 receive trial based on the TA1JS BK4819 APRS receiver.
        // The modem finds a pair of NRZI flags, then delivers raw levels.
        bus::write(R_TONE_GAIN, 0x80E0);
        bus::write(R_TONE_1, 22714);
        bus::write(R_TONE_2, 12389);
        bus::write(R_MODE, 0x3FC3);
        bus::write(R_SYNC, 0xFEFE);
        bus::write(R_CRC, 0xAA30);
        bus::write(R_LENGTH, CAPTURE_LENGTH);
        bus::write(R_THRESHOLD, (64 << 3) | 1);
        bus::write(R_IRQ_MASK, RX_SYNC | RX_WORD | RX_DONE);
        self.armed = true;
        self.restart();
    }

    fn tune(&self, api: &Api) {
        (api.set_tx_enabled)(false);
        (api.set_modulation)(0);
        (api.set_rx_freq)(self.frequency);
        (api.set_bandwidth)(true);
        (api.set_subaudio_rx)(0);
        (api.set_sql_level)(0);
        (api.enter_rx)();
        (api.set_holds_rx)(false);
        (api.set_af_out)(false);
        (api.set_backlight_hold)(true);
    }

    fn restart(&mut self) {
        self.decoder.reset();
        bus::write(R_CONTROL, RX_CLEAR);
        bus::write(R_CONTROL, 0);
        bus::write(R_IRQ, 0);
        bus::write(R_CONTROL, RX_ENABLE);
    }

    fn leave(&mut self, api: &Api) {
        if self.armed {
            bus::write(R_IRQ_MASK, 0);
            bus::write(R_CONTROL, RX_CLEAR);
            bus::write(R_IRQ, 0);
            for (reg, value) in SAVED.into_iter().zip(self.registers).skip(1) {
                bus::write(reg, value);
            }
            bus::write(R_IRQ_MASK, self.registers[0]);
            self.armed = false;
            (api.set_bandwidth)((api.get_master_wide)());
            (api.set_sql_level)((api.settings_get)(0) as u8);
        }
    }

    fn poll(&mut self, api: &Api) {
        if !self.armed || bus::read(R_STATUS) & 1 == 0 {
            return;
        }
        let start = (api.uptime_100us)();
        let mut last_word = start;
        let mut synced = false;
        loop {
            if bus::read(R_STATUS) & 1 != 0 {
                // A write to the IRQ register latches the events for the read.
                bus::write(R_IRQ, 0);
                let flags = bus::read(R_IRQ);
                if flags & RX_SYNC != 0 {
                    synced = true;
                    self.decoder.reset();
                    self.display.syncs = self.display.syncs.saturating_add(1);
                    self.display.dirty = true;
                }
                if synced && flags & RX_WORD != 0 {
                    for byte in bus::read(R_FIFO).to_le_bytes() {
                        self.decoder.feed_byte(byte, |packet| self.display.accept(packet));
                    }
                    last_word = (api.uptime_100us)();
                }
                if flags & RX_DONE != 0 {
                    break;
                }
            }
            if !synced {
                return;
            }
            let now = (api.uptime_100us)();
            // Drain the FIFO between UI frames. A false sync or lost carrier
            // must give the keypad and display control again.
            if now.wrapping_sub(last_word) >= 800 || now.wrapping_sub(start) >= 32_000 {
                break;
            }
            (api.delay_ms)(1);
        }
        self.restart();
    }
}

const COLS: usize = 26;
const PAGE: usize = 4 * COLS;

fn draw(api: &Api, state: &mut State) {
    let screen = &mut state.display;
    if !screen.dirty {
        return;
    }
    screen.dirty = false;
    let pal = app_theme::pal();
    (api.fill_rect)(0, 0, 160, 128, pal.bg);
    let mut digits = [0; 12];
    let n = (api.fmt_freq)(state.frequency, digits.as_mut_ptr()) as usize;
    app_theme::title(api, b"APRS RX", if state.armed { &digits[..n] } else { b"" });
    if !state.armed {
        label(api, 8, 27, b"NEEDS FD6818 (4819)", pal.warn, pal.bg);
        label(api, 8, 114, b"EXIT BACK", pal.dim, pal.bg);
        return;
    }
    label(api, 8, 20, b"PACKETS", pal.dim, pal.bg);
    count(api, 56, 20, screen.packets);
    label(api, 98, 20, b"SYNC", pal.dim, pal.bg);
    count(api, 128, 20, screen.syncs);
    if screen.packets == 0 {
        label(api, 8, 47, b"WAITING FOR PACKETS", pal.text, pal.bg);
    } else {
        label(api, 8, 40, &screen.source, pal.accent, pal.bg);
        label(api, 66, 40, b">", pal.dim, pal.bg);
        label(api, 76, 40, &screen.destination, pal.text, pal.bg);
        let base = screen.page * PAGE;
        for (row, chunk) in screen.info[base..screen.len]
            .chunks(COLS)
            .take(4)
            .enumerate()
        {
            label(api, 2, 57 + row as i16 * 12, chunk, pal.text, pal.bg);
        }
    }
    let hint: &[u8] = if screen.len > PAGE {
        b"UP/DN PAGE  EXIT BACK"
    } else {
        b"EXIT BACK"
    };
    label(api, 8, 114, hint, pal.dim, pal.bg);
}

fn count(api: &Api, x: i16, y: i16, value: u16) {
    let mut digits = [0; 10];
    let n = (api.fmt_u32)(u32::from(value), digits.as_mut_ptr()) as usize;
    let pal = app_theme::pal();
    label(api, x, y, &digits[..n], pal.text, pal.bg);
}

fn label(api: &Api, x: i16, y: i16, text: &[u8], fg: u16, bg: u16) {
    (api.draw_text)(x, y, text.as_ptr(), text.len() as u16, fg, bg, 1);
}

static mut API: *const Api = core::ptr::null();

#[no_mangle]
pub extern "C" fn app_entry(api: &Api, event: AppEvent) -> AppResult {
    unsafe { API = api };
    let state = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match event {
        AppEvent::Enter => state.enter(api),
        AppEvent::Tick { .. } => state.poll(api),
        AppEvent::Draw => {
            app_theme::load(api);
            draw(api, state);
        }
        AppEvent::Leave => state.leave(api),
        AppEvent::Key { id: KEY_EXIT, kind: KEY_SINGLE | KEY_LONG } => {
            state.leave(api);
            return AppResult::Exit;
        }
        AppEvent::Key { id: KEY_UP, kind: KEY_SINGLE } if state.display.page > 0 => {
            state.display.page -= 1;
            state.display.dirty = true;
        }
        AppEvent::Key { id: KEY_DOWN, kind: KEY_SINGLE }
            if (state.display.page + 1) * PAGE < state.display.len =>
        {
            state.display.page += 1;
            state.display.dirty = true;
        }
        AppEvent::Key { .. } => {}
    }
    AppResult::Continue
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    if let Some(api) = unsafe { API.as_ref() } {
        (api.app_fault)(0);
    }
    loop {}
}
