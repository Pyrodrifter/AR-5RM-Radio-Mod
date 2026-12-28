//! Sends timed tones over FM, for the apps in DIGITAL and SERIAL. The processor's cycle
//! counter times them, as in SSTV, so a tone starts within a few microseconds of its time.

use bf5rh_abi::Api;

#[cfg(target_os = "none")]
#[path = "rf_bus.rs"]
pub mod bus;

#[cfg(not(target_os = "none"))]
pub mod bus {
    pub fn write(addr: u8, value: u16) {
        crate::sim_rf_write(addr, value);
    }
    pub fn read(addr: u8) -> u16 {
        crate::sim_rf_read(addr)
    }
}

const R_FILTER: u8 = 0x2B;
const R_STATE: u8 = 0x30;
const R_GAIN: u8 = 0x70;
const R_TONE: u8 = 0x71;
/// As the firmware sets them for its own transmitted tones.
const TONE_ON: u16 = 0x8000 | (60 << 8);
const STATE_TX_TONE: u16 = 0xC3FA;

/// The RF chip's number for a tone in tenths of a hertz. A step is 0.097 Hz.
pub const fn word(tenths: u32) -> u16 {
    (tenths * 33_831 / 32_768) as u16
}

#[cfg(target_os = "none")]
pub fn ptt_down() -> bool {
    // PA10, low while pressed, on both radios.
    unsafe { (0x4800_0010 as *const u32).read_volatile() & 1 << 10 == 0 }
}
#[cfg(not(target_os = "none"))]
pub fn ptt_down() -> bool {
    bus::read(0x7F) == 1
}

/// The radio's switch is off. It stays powered until the main loop sees that, which it
/// can't while an app sends. Read many times over, so that a spike doesn't count.
#[cfg(target_os = "none")]
fn switched_off() -> bool {
    let (port, pin) = if cfg!(any(uv21r, uv25)) { (0x4800_0010, 15) } else { (0x4800_0410, 0) };
    (0..200).all(|_| unsafe { (port as *const u32).read_volatile() } >> pin & 1 != 0)
}
#[cfg(not(target_os = "none"))]
fn switched_off() -> bool {
    false
}

/// Tunes to the home screen's frequency, to hear whether it is in use.
#[inline(never)]
pub fn listen(api: &Api) {
    let hz = (api.get_master_freq)();
    (api.set_monitor)(false);
    (api.set_modulation)(0);
    (api.set_bandwidth)((api.get_master_wide)());
    (api.set_subaudio_rx)(0);
    (api.set_sql_level)((api.settings_get)(0).clamp(1, 9) as u8);
    (api.set_rx_freq)(hz);
    (api.set_tx_freq)(hz);
    (api.enter_rx)();
}

pub struct Air<'a> {
    api: &'a Api,
    /// Counts of the clock in 100 us, and whether that is the fast one.
    pub rate: u32,
    fast: bool,
    /// When the next tone starts.
    at: u32,
    filter: u16,
    /// PTT stops it. Not while a cable is in use, which moves the same pin.
    pub watch: bool,
}

impl<'a> Air<'a> {
    /// Keys the transmitter at Low power, on the home screen's frequency. None if the
    /// radio doesn't allow it there.
    #[inline(never)]
    pub fn open(api: &'a Api, first: u16) -> Option<Air<'a>> {
        let rate = measure(api);
        (api.set_backlight_hold)(true);
        (api.set_power)(1);
        (api.set_subaudio_tx)(0);
        (api.set_tx_enabled)(true);
        (api.set_ptt)(true);
        if (api.tx_state)() & 1 == 0 {
            close(api);
            return None;
        }
        let filter = bus::read(R_FILTER);
        // Sends the tones flat, without the voice filters.
        bus::write(R_FILTER, filter | 0b111);
        bus::write(R_TONE, first);
        bus::write(R_GAIN, TONE_ON);
        bus::write(R_STATE, 0);
        bus::write(R_STATE, STATE_TX_TONE);
        (api.delay_ms)(200);
        let mut air = Air { api, rate: rate.unwrap_or(1), fast: rate.is_some(), at: 0, filter, watch: true };
        air.at = air.now();
        Some(air)
    }

    fn now(&self) -> u32 {
        if self.fast { cycles() } else { (self.api.uptime_100us)() }
    }

    /// When the next tone is due, waits for that and starts it, to last this many counts.
    /// False if PTT was pressed or the radio switched off.
    #[inline(never)]
    pub fn counts(&mut self, word: u16, counts: u32) -> bool {
        // The firmware's clock has to be read every six seconds, or it falls behind.
        let _ = (self.api.uptime_100us)();
        while (self.now().wrapping_sub(self.at) as i32) < 0 {
            if self.watch && ptt_down() || switched_off() {
                return false;
            }
        }
        bus::write(R_TONE, word);
        self.at = self.at.wrapping_add(counts);
        true
    }

    pub fn tone(&mut self, word: u16, us: u32) -> bool {
        self.counts(word, us / 100 * self.rate + us % 100 * self.rate / 100)
    }

    /// Lets the last tone end, then goes back to receive.
    #[inline(never)]
    pub fn finish(mut self, going: bool) -> bool {
        let done = going && self.counts(0, 0);
        bus::write(R_TONE, 0);
        bus::write(R_GAIN, 0);
        bus::write(R_FILTER, self.filter);
        close(self.api);
        done
    }
}

fn close(api: &Api) {
    (api.set_ptt)(false);
    (api.set_tx_enabled)(false);
    (api.set_backlight_hold)(false);
    listen(api);
}

/// Cycles in 100 us: 10800 at 108 MHz. None if the counter doesn't run.
#[cfg(target_os = "none")]
fn measure(api: &Api) -> Option<u32> {
    const DEMCR: *mut u32 = 0xE000_EDFC as *mut u32;
    const DWT_CTRL: *mut u32 = 0xE000_1000 as *mut u32;
    unsafe {
        DEMCR.write_volatile(DEMCR.read_volatile() | 1 << 24);
        DWT_CTRL.write_volatile(DWT_CTRL.read_volatile() | 1);
    }
    let edge = || {
        let t = (api.uptime_100us)();
        while (api.uptime_100us)() == t {}
        (t, cycles())
    };
    let (t0, c0) = edge();
    while (api.uptime_100us)().wrapping_sub(t0) < 200 {}
    let (t1, c1) = edge();
    let ticks = t1.wrapping_sub(t0);
    let rate = (c1.wrapping_sub(c0) + ticks / 2) / ticks;
    (5_000..20_000).contains(&rate).then_some(rate)
}
#[cfg(not(target_os = "none"))]
fn measure(_: &Api) -> Option<u32> {
    None
}

#[cfg(target_os = "none")]
fn cycles() -> u32 {
    unsafe { (0xE000_1004 as *const u32).read_volatile() }
}
#[cfg(not(target_os = "none"))]
fn cycles() -> u32 {
    0
}
