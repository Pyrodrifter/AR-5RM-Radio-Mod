use at32f421_pac as pac;

const RDA_SCL_BIT: u32 = 1 << 15; // PC15

#[cfg(not(feature = "uv21r-nrf"))]
pub fn init_rda5807_scl_pin(gpioc: &pac::Gpioc) {
    gpioc.cfgr().modify(|_, w| unsafe { w.iomc15().bits(0b01) });
    gpioc.scr().write(|w| unsafe { w.bits(RDA_SCL_BIT) });
}

/// UV-21R: PC15 is the LCD DC line, and the FM chip's pins are not known yet.
#[cfg(feature = "uv21r-nrf")]
pub fn init_rda5807_scl_pin(_gpioc: &pac::Gpioc) {}

#[cfg(feature = "uv21r-nrf")]
pub fn set_rda5807_scl(_gpioc: &pac::Gpioc, _high: bool) {
    let _ = RDA_SCL_BIT;
}

#[cfg(not(feature = "uv21r-nrf"))]
pub fn set_rda5807_scl(gpioc: &pac::Gpioc, high: bool) {
    if high {
        gpioc.scr().write(|w| unsafe { w.bits(RDA_SCL_BIT) });
    } else {
        gpioc.clr().write(|w| unsafe { w.bits(RDA_SCL_BIT) });
    }
}
