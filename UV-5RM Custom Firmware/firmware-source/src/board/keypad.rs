#[cfg(not(feature = "uv21r-nrf"))]
mod pins {
    use at32f421_pac as pac;

    const COL_MASK: u32 = 0x0F00; // PB8-11
    const ROW_MASK: u32 = 0x0078; // PB3-6
    const SIDE2_BIT: u32 = 1 << 15; // PA15

    /// PB8-11 push-pull output (idle high = no column selected). PB3-6 input
    /// with pull-up.
    pub fn init_keypad_pins(gpiob: &pac::Gpiob) {
        gpiob.cfgr().modify(|_, w| unsafe {
            w.iomc8()
                .bits(0b01)
                .iomc9()
                .bits(0b01)
                .iomc10()
                .bits(0b01)
                .iomc11()
                .bits(0b01)
                .iomc3()
                .bits(0b00)
                .iomc4()
                .bits(0b00)
                .iomc5()
                .bits(0b00)
                .iomc6()
                .bits(0b00)
        });
        gpiob.pull().modify(|_, w| unsafe {
            w.pull3()
                .bits(0b01)
                .pull4()
                .bits(0b01)
                .pull5()
                .bits(0b01)
                .pull6()
                .bits(0b01)
        });
        set_keypad_rows_idle(gpiob);
    }

    pub fn set_keypad_rows_idle(gpiob: &pac::Gpiob) {
        gpiob.scr().write(|w| unsafe { w.bits(COL_MASK) });
    }

    pub fn set_keypad_row(gpiob: &pac::Gpiob, phase: u8) {
        set_keypad_rows_idle(gpiob);
        let pin = match phase {
            1 => 8u8,
            2 => 9,
            3 => 10,
            4 => 11,
            _ => return,
        };
        gpiob.clr().write(|w| unsafe { w.bits(1u32 << pin) });
    }

    pub fn read_keypad_column(gpiob: &pac::Gpiob) -> Option<u8> {
        let rows_low = !gpiob.idt().read().bits() & ROW_MASK;
        if rows_low == 0 {
            None
        } else {
            Some((rows_low >> 3).trailing_zeros() as u8)
        }
    }

    pub fn init_side_key2_pin(gpioa: &pac::Gpioa) {
        gpioa.cfgr().modify(|_, w| unsafe { w.iomc15().bits(0b00) });
        gpioa.pull().modify(|_, w| unsafe { w.pull15().bits(0b01) });
    }

    pub fn read_side_key2(gpioa: &pac::Gpioa) -> bool {
        gpioa.idt().read().bits() & SIDE2_BIT == 0
    }
}

/// UV-21R matrix, mapped key by key on the radio. Each row is pulled low in
/// turn and the columns PB4/PB10/PB11/PB9 are read with pull-ups:
///
/// | row  | PB4 | PB10 | PB11 | PB9  |
/// |------|-----|------|------|------|
/// | PC13 | 1   | 2    | 3    | *    |
/// | PC14 | 4   | 5    | 6    | 0    |
/// | PB14 | 7   | 8    | 9    | #    |
/// | PF6  | UP  | DOWN | MENU | EXIT |
///
/// The side keys short a row to ground (top PC14, middle PB14, bottom PF6), so
/// a row must never be driven high: idle rows are inputs with pull-ups.
#[cfg(feature = "uv21r-nrf")]
mod pins {
    use at32f421_pac as pac;

    type Port = pac::gpioa::RegisterBlock;

    fn rows() -> [(&'static Port, u32); 4] {
        unsafe {
            let c = &*pac::Gpioc::ptr();
            [
                (c, 13),
                (c, 14),
                (&*pac::Gpiob::ptr(), 14),
                (&*pac::Gpiof::ptr(), 6),
            ]
        }
    }

    fn is_low(row: usize) -> bool {
        let (port, pin) = rows()[row];
        port.idt().read().bits() & (1 << pin) == 0
    }

    pub fn init_keypad_pins(gpiob: &pac::Gpiob) {
        gpiob.cfgr().modify(|_, w| unsafe {
            w.iomc4().bits(0).iomc9().bits(0).iomc10().bits(0).iomc11().bits(0)
        });
        gpiob.pull().modify(|_, w| unsafe {
            w.pull4().bits(1).pull9().bits(1).pull10().bits(1).pull11().bits(1)
        });
        for (port, pin) in rows() {
            port.pull().modify(|r, w| unsafe {
                w.bits(r.bits() & !(3 << (pin * 2)) | 1 << (pin * 2))
            });
        }
        set_keypad_rows_idle(gpiob);
    }

    pub fn set_keypad_rows_idle(gpiob: &pac::Gpiob) {
        set_keypad_row(gpiob, 0);
    }

    /// Phases 1-4 pull one row low; phase 0 releases them all.
    pub fn set_keypad_row(_gpiob: &pac::Gpiob, phase: u8) {
        for (i, (port, pin)) in rows().into_iter().enumerate() {
            let mode = (i + 1 == phase as usize) as u32;
            port.clr().write(|w| unsafe { w.bits(1 << pin) });
            port.cfgr().modify(|r, w| unsafe {
                w.bits(r.bits() & !(3 << (pin * 2)) | mode << (pin * 2))
            });
        }
    }

    pub fn read_keypad_column(gpiob: &pac::Gpiob) -> Option<u8> {
        let low = !gpiob.idt().read().bits();
        [4, 10, 11, 9].iter().position(|pin| low >> pin & 1 != 0).map(|c| c as u8)
    }

    /// Bottom, middle and top side key. Only valid while the rows are idle.
    pub fn read_side_keys() -> [bool; 3] {
        [is_low(3), is_low(2), is_low(1)]
    }
}

pub use pins::*;
