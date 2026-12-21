use at32f421_pac as pac;

#[cfg(not(feature = "uv21r-nrf"))]
const RDA_SCL_BIT: u32 = 1 << 15; // PC15
#[cfg(feature = "uv21r-nrf")]
const RDA_SCL_BIT: u32 = 1 << 4; // PA4

#[cfg(not(feature = "uv21r-nrf"))]
pub fn init_rda5807_scl_pin(gpioc: &pac::Gpioc) {
    gpioc.cfgr().modify(|_, w| unsafe { w.iomc15().bits(0b01) });
    gpioc.scr().write(|w| unsafe { w.bits(RDA_SCL_BIT) });
}

/// UV-21R: the RDA5807 answers with SCL on PA4 and SDA on PB6 (chip ID 0x5804).
#[cfg(feature = "uv21r-nrf")]
pub fn init_rda5807_scl_pin(gpioc: &pac::Gpioc) {
    set_rda5807_scl(gpioc, true);
    unsafe { &*pac::Gpioa::ptr() }
        .cfgr()
        .modify(|_, w| unsafe { w.iomc4().bits(0b01) });
}

#[cfg(feature = "uv21r-nrf")]
pub fn set_rda5807_scl(_gpioc: &pac::Gpioc, high: bool) {
    let gpioa = unsafe { &*pac::Gpioa::ptr() };
    if high {
        gpioa.scr().write(|w| unsafe { w.bits(RDA_SCL_BIT) });
    } else {
        gpioa.clr().write(|w| unsafe { w.bits(RDA_SCL_BIT) });
    }
}

#[cfg(not(feature = "uv21r-nrf"))]
pub fn set_rda5807_scl(gpioc: &pac::Gpioc, high: bool) {
    if high {
        gpioc.scr().write(|w| unsafe { w.bits(RDA_SCL_BIT) });
    } else {
        gpioc.clr().write(|w| unsafe { w.bits(RDA_SCL_BIT) });
    }
}
