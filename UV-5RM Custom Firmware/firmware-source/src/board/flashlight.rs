use at32f421_pac as pac;

const FLASHLIGHT_BIT: u32 = 1 << 7; // PF7, or PB7 on the UV-21R

/// UV-21R: the torch is PB7 (PF7 is the backlight), active high.
#[cfg(feature = "uv21r-nrf")]
pub fn init_flashlight_pin(gpiof: &pac::Gpiof) {
    set_flashlight(gpiof, false);
    unsafe { &*pac::Gpiob::ptr() }
        .cfgr()
        .modify(|_, w| unsafe { w.iomc7().bits(0b01) });
}

#[cfg(feature = "uv21r-nrf")]
pub fn set_flashlight(_gpiof: &pac::Gpiof, on: bool) {
    let gpiob = unsafe { &*pac::Gpiob::ptr() };
    if on {
        gpiob.scr().write(|w| unsafe { w.bits(FLASHLIGHT_BIT) });
    } else {
        gpiob.clr().write(|w| unsafe { w.bits(FLASHLIGHT_BIT) });
    }
}

#[cfg(not(feature = "uv21r-nrf"))]
pub fn init_flashlight_pin(gpiof: &pac::Gpiof) {
    gpiof.cfgr().modify(|_, w| unsafe { w.iomc7().bits(0b01) });
}

#[cfg(not(feature = "uv21r-nrf"))]
pub fn set_flashlight(gpiof: &pac::Gpiof, on: bool) {
    if on {
        gpiof.scr().write(|w| unsafe { w.bits(FLASHLIGHT_BIT) });
    } else {
        gpiof.clr().write(|w| unsafe { w.bits(FLASHLIGHT_BIT) });
    }
}
