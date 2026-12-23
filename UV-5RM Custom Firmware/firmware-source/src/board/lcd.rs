use at32f421_pac as pac;

const CS_BIT: u32 = 1 << 2; // PB2
const RST_BIT: u32 = 1 << 12; // PB12
const DC_BIT: u32 = 1 << 14; // PB14
const BACKLIGHT_BIT: u32 = 1 << 4; // PA4
#[cfg(feature = "ar5rm-nrf")]
const BACKLIGHT: (u32, *const pac::gpioa::RegisterBlock) =
    (BACKLIGHT_BIT, pac::Gpioa::ptr());

/// PB2/PB12/PB14 push-pull output, idle high (CS/RESET deasserted). PB13/
/// PB15 = SPI2_SCK/MOSI, AF0.
pub fn init_lcd_control_pins(gpiob: &pac::Gpiob) {
    gpiob.cfgr().modify(|_, w| unsafe {
        w.iomc2()
            .bits(0b01)
            .iomc12()
            .bits(0b01)
            .iomc13()
            .bits(0b10)
            .iomc14()
            .bits(0b01)
            .iomc15()
            .bits(0b10)
    });
    gpiob
        .muxh()
        .modify(|_, w| unsafe { w.muxh13().bits(0).muxh15().bits(0) });
    gpiob.scr().write(|w| unsafe { w.bits(CS_BIT | RST_BIT) });
}

pub fn set_lcd_cs(gpiob: &pac::Gpiob, high: bool) {
    if high {
        gpiob.scr().write(|w| unsafe { w.bits(CS_BIT) });
    } else {
        gpiob.clr().write(|w| unsafe { w.bits(CS_BIT) });
    }
}

pub fn set_lcd_dc(gpiob: &pac::Gpiob, data_mode: bool) {
    if data_mode {
        gpiob.scr().write(|w| unsafe { w.bits(DC_BIT) });
    } else {
        gpiob.clr().write(|w| unsafe { w.bits(DC_BIT) });
    }
}

pub fn set_lcd_reset(gpiob: &pac::Gpiob, high: bool) {
    if high {
        gpiob.scr().write(|w| unsafe { w.bits(RST_BIT) });
    } else {
        gpiob.clr().write(|w| unsafe { w.bits(RST_BIT) });
    }
}

/// Eight "pin on" words, then eight "pin off" words, for the port's SCR
/// register (low half sets, high half clears). Any eight in a row are one
/// dimming cycle: starting at word 8 - n gives n eighths of full brightness.
#[cfg(feature = "ar5rm-nrf")]
static DIM: [u32; 16] = {
    let mut t = [BACKLIGHT.0; 16];
    let mut i = 8;
    while i < 16 {
        t[i] = BACKLIGHT.0 << 16;
        i += 1;
    }
    t
};

/// Backlight at `level` eighths; anything but 1-7 is full. The UV-21R's pin
/// has no timer output, so TMR1 has DMA channel 5 write the pin instead, on
/// both radios. 25 kHz: out of hearing, and no work for the CPU.
#[cfg(feature = "ar5rm-nrf")]
pub fn dim_lcd_backlight(gpioa: &pac::Gpioa, on: bool, level: u8) {
    let dma = unsafe { &*pac::Dma1::ptr() };
    if !on || !(1..=7).contains(&level) {
        dma.c5ctrl().reset();
        set_lcd_backlight(gpioa, on);
        return;
    }
    let start = &DIM[8 - level as usize] as *const u32 as u32;
    // Runs every main-loop tick: leave a cycle that is already right alone.
    if dma.c5ctrl().read().chen().bit_is_set() && dma.c5maddr().read().bits() == start {
        return;
    }
    let tmr = unsafe { &*pac::Tmr1::ptr() };
    dma.c5ctrl().reset();
    unsafe {
        dma.c5maddr().write(|w| w.bits(start));
        dma.c5paddr().write(|w| w.bits((*BACKLIGHT.1).scr().as_ptr() as u32));
        dma.c5dtcnt().write(|w| w.bits(8));
        dma.c5ctrl().write(|w| {
            w.mwidth().bits(0b10).pwidth().bits(0b10);
            w.mincm().set_bit().lm().set_bit().dtd().set_bit().chen().set_bit()
        });
        tmr.pr().write(|w| w.bits(crate::hal::clock::SCLK_HZ / (8 * 25_000) - 1));
    }
    tmr.iden().write(|w| w.ovfden().set_bit());
    tmr.ctrl1().write(|w| w.tmren().set_bit());
}

pub fn init_lcd_backlight_pin(gpioa: &pac::Gpioa) {
    gpioa.cfgr().modify(|_, w| unsafe { w.iomc4().bits(0b01) });
}

pub fn set_lcd_backlight(gpioa: &pac::Gpioa, on: bool) {
    if on {
        gpioa.scr().write(|w| unsafe { w.bits(BACKLIGHT_BIT) });
    } else {
        gpioa.clr().write(|w| unsafe { w.bits(BACKLIGHT_BIT) });
    }
}
