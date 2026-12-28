use at32f421_pac as pac;

const POWER_LATCH_BIT: u32 = 1 << 6; // PF6

pub fn init_power_latch_pin(gpiof: &pac::Gpiof) {
    gpiof.cfgr().modify(|_, w| unsafe { w.iomc6().bits(0b01) });
}

pub fn set_power_latch(gpiof: &pac::Gpiof, on: bool) {
    if on {
        gpiof.scr().write(|w| unsafe { w.bits(POWER_LATCH_BIT) });
    } else {
        gpiof.clr().write(|w| unsafe { w.bits(POWER_LATCH_BIT) });
    }
}

#[cfg(not(feature = "uv25"))]
const POWER_KEY_BIT: u32 = 1 << 0; // PB0

#[cfg(not(feature = "uv25"))]
pub fn init_power_key_pin(gpiob: &pac::Gpiob) {
    gpiob.cfgr().modify(|_, w| unsafe { w.iomc0().bits(0b00) });
    gpiob.pull().modify(|_, w| unsafe { w.pull0().bits(0b01) });
}

#[cfg(not(feature = "uv25"))]
pub fn read_power_key(gpiob: &pac::Gpiob) -> bool {
    gpiob.idt().read().bits() & POWER_KEY_BIT != 0
}

/// UV-25: the knob is on PA15, high when it is off. PB0 is a side key there and reads
/// high at rest, so the AR-5RM's test would switch the radio off at once. The pull is
/// left as the bootloader set it, which is how it was tried on a radio.
#[cfg(feature = "uv25")]
pub fn init_power_key_pin(_gpiob: &pac::Gpiob) {
    let gpioa = unsafe { &*pac::Gpioa::ptr() };
    gpioa.cfgr().modify(|_, w| unsafe { w.iomc15().bits(0b00) });
}

#[cfg(feature = "uv25")]
pub fn read_power_key(_gpiob: &pac::Gpiob) -> bool {
    unsafe { &*pac::Gpioa::ptr() }.idt().read().bits() & 1 << 15 != 0
}
