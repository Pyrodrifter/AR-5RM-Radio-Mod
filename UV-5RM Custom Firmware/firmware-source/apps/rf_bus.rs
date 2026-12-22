//! Shared GPIO access to the RF chip inside overlay apps.

use core::ptr::{read_volatile, write_volatile};

const A: usize = 0x4800_0000;
const C: usize = 0x4800_0800;
const CFGR: usize = 0x00;
const PULL: usize = 0x0C;
const IDT: usize = 0x10;
const SCR: usize = 0x18;
const CLR: usize = 0x28;
const LE: u32 = 1 << 13; // PC13
const SCK: u32 = 1 << 2; // PA2
const SDA: u32 = 1 << 3; // PA3
const SDA_FIELD: u32 = 3 << 6;

fn set(port: usize, bit: u32, high: bool) {
    let reg = port + if high { SCR } else { CLR };
    unsafe { write_volatile(reg as *mut u32, bit) };
}

/// At least the driver's 1 us at 120 MHz.
fn pause() {
    for _ in 0..40 {
        unsafe { core::arch::asm!("nop") };
    }
}

fn bits(byte: u8) {
    let mut mask = 0x80u8;
    while mask != 0 {
        set(A, SCK, false);
        set(A, SDA, byte & mask != 0);
        pause();
        set(A, SCK, true);
        pause();
        mask >>= 1;
    }
}

fn sda_output(output: bool) {
    unsafe {
        let cfg = read_volatile((A + CFGR) as *const u32) & !SDA_FIELD;
        write_volatile((A + CFGR) as *mut u32, cfg | if output { 1 << 6 } else { 0 });
        let pull = read_volatile((A + PULL) as *const u32) & !SDA_FIELD;
        write_volatile((A + PULL) as *mut u32, pull | if output { 0 } else { 1 << 6 });
    }
}

pub fn write(addr: u8, value: u16) {
    set(C, LE, false);
    pause();
    bits(addr & 0x7F);
    bits((value >> 8) as u8);
    bits(value as u8);
    set(C, LE, true);
    pause();
    set(A, SCK, false);
}

pub fn read(addr: u8) -> u16 {
    set(C, LE, false);
    pause();
    bits(addr | 0x80);
    set(A, SCK, false);
    pause();
    sda_output(false);
    pause();
    let mut data = 0u16;
    for _ in 0..16 {
        data <<= 1;
        set(A, SCK, true);
        if unsafe { read_volatile((A + IDT) as *const u32) } & SDA != 0 {
            data |= 1;
        }
        pause();
        set(A, SCK, false);
        pause();
    }
    sda_output(true);
    set(C, LE, true);
    pause();
    set(A, SDA, false);
    set(A, SCK, false);
    data
}
