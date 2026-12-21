use at32f421_pac as pac;

#[cfg(not(feature = "uv21r-nrf"))]
const POWER_LATCH_BIT: u32 = 1 << 6; // PF6

#[cfg(not(feature = "uv21r-nrf"))]
pub fn init_power_latch_pin(gpiof: &pac::Gpiof) {
    gpiof.cfgr().modify(|_, w| unsafe { w.iomc6().bits(0b01) });
}

#[cfg(not(feature = "uv21r-nrf"))]
pub fn set_power_latch(gpiof: &pac::Gpiof, on: bool) {
    if on {
        gpiof.scr().write(|w| unsafe { w.bits(POWER_LATCH_BIT) });
    } else {
        gpiof.clr().write(|w| unsafe { w.bits(POWER_LATCH_BIT) });
    }
}

// UV-21R: PF6 is the bottom side key. With the knob off, PA8 alone keeps the
// radio powered: dropping PB0 changes nothing, dropping PA8 kills it at once.
// PA8 is also the NOR chip select, so it idles high whenever the NOR is idle.
// PB0 is driven high by the bootloader; its job is unknown, so it follows.
#[cfg(feature = "uv21r-nrf")]
fn uv21_gpiob() -> &'static pac::gpioa::RegisterBlock {
    unsafe { &*pac::Gpiob::ptr() }
}

#[cfg(feature = "uv21r-nrf")]
pub fn init_power_latch_pin(_gpiof: &pac::Gpiof) {
    uv21_gpiob().cfgr().modify(|_, w| unsafe { w.iomc0().bits(0b01) });
}

#[cfg(feature = "uv21r-nrf")]
pub fn set_power_latch(_gpiof: &pac::Gpiof, on: bool) {
    if on {
        uv21_gpiob().scr().write(|w| unsafe { w.bits(1) });
    } else {
        uv21_gpiob().clr().write(|w| unsafe { w.bits(1) });
        unsafe { &*pac::Gpioa::ptr() }
            .clr()
            .write(|w| unsafe { w.bits(1 << 8) });
    }
}

#[cfg(not(feature = "uv21r-nrf"))]
const POWER_KEY_BIT: u32 = 1 << 0; // PB0
#[cfg(feature = "uv21r-nrf")]
const POWER_KEY_BIT: u32 = 1 << 15; // PA15

#[cfg(not(feature = "uv21r-nrf"))]
pub fn init_power_key_pin(gpiob: &pac::Gpiob) {
    gpiob.cfgr().modify(|_, w| unsafe { w.iomc0().bits(0b00) });
    gpiob.pull().modify(|_, w| unsafe { w.pull0().bits(0b01) });
}

#[cfg(not(feature = "uv21r-nrf"))]
pub fn read_power_key(gpiob: &pac::Gpiob) -> bool {
    gpiob.idt().read().bits() & POWER_KEY_BIT != 0
}

/// UV-21R: PA15 is held low while the volume knob is on and rises when it is
/// switched off.
#[cfg(feature = "uv21r-nrf")]
pub fn init_power_key_pin(_gpiob: &pac::Gpiob) {
    let gpioa = unsafe { &*pac::Gpioa::ptr() };
    gpioa.pull().modify(|_, w| unsafe { w.pull15().bits(0b01) });
    gpioa.cfgr().modify(|_, w| unsafe { w.iomc15().bits(0b00) });
}

#[cfg(feature = "uv21r-nrf")]
pub fn read_power_key(_gpiob: &pac::Gpiob) -> bool {
    unsafe { &*pac::Gpioa::ptr() }.idt().read().bits() & POWER_KEY_BIT != 0
}
