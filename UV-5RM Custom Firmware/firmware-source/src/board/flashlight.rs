use at32f421_pac as pac;

const FLASHLIGHT_BIT: u32 = 1 << 7; // PF7

#[cfg(feature = "uv21r-nrf")]
pub fn init_flashlight_pin(_gpiof: &pac::Gpiof) {}

/// UV-21R: PF7 is the backlight; the flashlight pin is not known yet.
#[cfg(feature = "uv21r-nrf")]
pub fn set_flashlight(_gpiof: &pac::Gpiof, _on: bool) {
    let _ = FLASHLIGHT_BIT;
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
