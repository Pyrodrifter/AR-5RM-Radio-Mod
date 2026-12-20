//! UV-21R bring-up probe, round 3 (pin search). Round 2 notes follow. ARMv6-M build (also runs on the confirmed M4).
//!
//! 1. USART1 on PA9/PA10 at 115200 from the 8 MHz HICK (as round 1), backlight PF7 on.
//! 2. Reads only: FD6818 register 0 (chip ID, 0x4819 on the AR-5RM) over SCK=PA2,
//!    SDIO=PA3 with each candidate LE pin; SPI NOR JEDEC ID (0x9F) over
//!    SCK=PA5, MISO=PA6, MOSI=PA7 with each candidate CS pin.
//! 3. LCD sweep: RST=PB12, SCK=PB13, MOSI=PB15 bit-banged. For each candidate DC pin
//!    every other candidate is held low (so whichever is CS is selected), the panel
//!    is initialised and filled with a colour plus N black bars at the top, where N
//!    is the candidate number. Each try stays up for about 3 s, then the next.
//!
//! Never writes the RF chip or the NOR, never keys the transmitter.
#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;

const CRM: u32 = 0x4002_1000;
const GPIOA: u32 = 0x4800_0000;
const GPIOB: u32 = 0x4800_0400;
const GPIOC: u32 = 0x4800_0800;
const GPIOF: u32 = 0x4800_1400;
const USART1: u32 = 0x4001_3800;

fn rd(a: u32) -> u32 {
    unsafe { core::ptr::read_volatile(a as *const u32) }
}
fn wr(a: u32, v: u32) {
    unsafe { core::ptr::write_volatile(a as *mut u32, v) }
}

#[derive(Clone, Copy)]
struct Pin(u32, u8, u8); // port base, pin, port letter

impl Pin {
    fn out(self) {
        let c = rd(self.0);
        wr(self.0, (c & !(3 << (2 * self.1))) | (1 << (2 * self.1)));
        let p = rd(self.0 + 0x0C);
        wr(self.0 + 0x0C, p & !(3 << (2 * self.1)));
    }
    fn input_pullup(self) {
        let c = rd(self.0);
        wr(self.0, c & !(3 << (2 * self.1)));
        let p = rd(self.0 + 0x0C);
        wr(self.0 + 0x0C, (p & !(3 << (2 * self.1))) | (1 << (2 * self.1)));
    }
    fn set(self, high: bool) {
        if high {
            wr(self.0 + 0x18, 1 << self.1);
        } else {
            wr(self.0 + 0x28, 1 << self.1);
        }
    }
    fn get(self) -> bool {
        rd(self.0 + 0x10) & (1 << self.1) != 0
    }
    fn name(self) {
        puts("P");
        putc(self.2);
        dec(self.1 as u32);
    }
}

const fn pa(n: u8) -> Pin {
    Pin(GPIOA, n, b'A')
}
const fn pb(n: u8) -> Pin {
    Pin(GPIOB, n, b'B')
}
const fn pc(n: u8) -> Pin {
    Pin(GPIOC, n, b'C')
}

fn putc(c: u8) {
    let mut n = 0u32;
    while rd(USART1) & (1 << 7) == 0 {
        n += 1;
        if n > 100_000 {
            return;
        }
    }
    wr(USART1 + 4, c as u32);
}
fn puts(s: &str) {
    for b in s.bytes() {
        putc(b);
    }
}
fn hex16(v: u32) {
    for i in (0..4).rev() {
        let d = ((v >> (i * 4)) & 0xF) as u8;
        putc(if d < 10 { b'0' + d } else { b'A' + d - 10 });
    }
}
fn dec(v: u32) {
    if v >= 10 {
        putc(b'0' + (v / 10) as u8);
    }
    putc(b'0' + (v % 10) as u8);
}
fn delay(n: u32) {
    for _ in 0..n {
        cortex_m::asm::nop();
    }
}
fn ms(n: u32) {
    delay(n * 1600);
}

// --- FD6818 3-wire read, as drivers/fd6818b.rs does it ---
const RF_SCK: Pin = pa(2);
const RF_SDIO: Pin = pa(3);

fn rf_read(le: Pin, addr: u8) -> u32 {
    le.out();
    le.set(true);
    RF_SCK.out();
    RF_SDIO.out();
    RF_SCK.set(false);
    delay(20);
    le.set(false);
    delay(10);
    let a = addr | 0x80;
    for i in (0..8).rev() {
        RF_SCK.set(false);
        RF_SDIO.set(a >> i & 1 != 0);
        delay(10);
        RF_SCK.set(true);
        delay(10);
    }
    RF_SCK.set(false);
    delay(10);
    RF_SDIO.input_pullup();
    delay(10);
    let mut v = 0u32;
    for _ in 0..16 {
        v <<= 1;
        RF_SCK.set(true);
        if RF_SDIO.get() {
            v |= 1;
        }
        delay(10);
        RF_SCK.set(false);
        delay(10);
    }
    RF_SDIO.out();
    le.set(true);
    delay(10);
    RF_SDIO.set(false);
    v
}

// --- SPI NOR JEDEC ID, bit-banged mode 0 ---
const NOR_SCK: Pin = pa(5);
const NOR_MISO: Pin = pa(6);
const NOR_MOSI: Pin = pa(7);

fn nor_xfer(b: u8) -> u8 {
    let mut r = 0u8;
    for i in (0..8).rev() {
        NOR_MOSI.set(b >> i & 1 != 0);
        delay(5);
        NOR_SCK.set(true);
        r = (r << 1) | NOR_MISO.get() as u8;
        delay(5);
        NOR_SCK.set(false);
    }
    r
}

fn nor_jedec(cs: Pin) -> u32 {
    NOR_SCK.out();
    NOR_MOSI.out();
    NOR_MISO.input_pullup();
    NOR_SCK.set(false);
    cs.out();
    cs.set(true);
    delay(50);
    cs.set(false);
    delay(10);
    nor_xfer(0x9F);
    let id = (nor_xfer(0) as u32) << 16 | (nor_xfer(0) as u32) << 8 | nor_xfer(0) as u32;
    cs.set(true);
    id
}

// --- LCD ---
const L_RST: Pin = pb(12);
const L_SCK: Pin = pb(13);
const L_MOSI: Pin = pb(15);
const BACKLIGHT: Pin = Pin(GPIOF, 7, b'F');

fn spi(b: u8) {
    for i in (0..8).rev() {
        L_MOSI.set(b >> i & 1 != 0);
        L_SCK.set(true);
        L_SCK.set(false);
    }
}
fn cmd(dc: Pin, c: u8, data: &[u8]) {
    dc.set(false);
    spi(c);
    dc.set(true);
    for &d in data {
        spi(d);
    }
}

const COLORS: [(u16, &str); 10] = [
    (0xF800, "red"),
    (0x07E0, "green"),
    (0x001F, "blue"),
    (0xFFFF, "white"),
    (0xFFE0, "yellow"),
    (0x07FF, "cyan"),
    (0xF81F, "magenta"),
    (0xFD20, "orange"),
    (0x8410, "grey"),
    (0x780F, "purple"),
];

fn lcd_try(dc: Pin, n: usize) {
    let (color, cname) = COLORS[n % COLORS.len()];
    L_RST.set(false);
    ms(20);
    L_RST.set(true);
    ms(150);
    cmd(dc, 0x01, &[]);
    ms(150);
    cmd(dc, 0x11, &[]);
    ms(150);
    cmd(dc, 0x3A, &[0x05]);
    cmd(dc, 0x36, &[0x00]);
    cmd(dc, 0x29, &[]);
    cmd(dc, 0x2A, &[0, 0, 0, 131]);
    cmd(dc, 0x2B, &[0, 0, 0, 161]);
    cmd(dc, 0x2C, &[]);
    for y in 0..162u32 {
        // Bars 6 px tall with 6 px gaps from the top: n+1 of them.
        let bar = y < 12 * (n as u32 + 1) && (y % 12) < 6;
        let c = if bar { 0 } else { color };
        for _ in 0..132 {
            spi((c >> 8) as u8);
            spi(c as u8);
        }
    }
    puts("LCD try ");
    dec(n as u32 + 1);
    puts(" DC=");
    dc.name();
    puts(" ");
    puts(cname);
    puts(" with ");
    dec(n as u32 + 1);
    puts(" bars\r\n");
}


// Pins the search may drive. Known keys (PA10 PB14 PC14 PF6, pull-up inputs PA15 PB1),
// UART PA9, NOR PA5-PA8, ADC PA0/PA1, SWD PA13/PA14, backlight PF7 and PB0 (left
// high by the bootloader, maybe a power latch) are left alone.
const POOL: [Pin; 22] = [
    pa(2), pa(3), pa(4), pa(11), pa(12),
    pb(2), pb(3), pb(4), pb(5), pb(6), pb(7), pb(8), pb(9), pb(10), pb(11), pb(12), pb(13), pb(15),
    pc(13), pc(15), Pin(GPIOF, 0, b'F'), Pin(GPIOF, 1, b'F'),
];

fn pool_idle() {
    for p in POOL {
        p.out();
        p.set(true);
    }
}

fn rf_try(sck: Pin, sdio: Pin, le: Pin) -> u32 {
    sck.set(false);
    le.set(false);
    delay(4);
    let a = 0x80u8;
    for i in (0..8).rev() {
        sck.set(false);
        sdio.set(a >> i & 1 != 0);
        delay(2);
        sck.set(true);
        delay(2);
    }
    sck.set(false);
    sdio.input_pullup();
    delay(4);
    let mut v = 0u32;
    for _ in 0..16 {
        v <<= 1;
        sck.set(true);
        if sdio.get() {
            v |= 1;
        }
        delay(2);
        sck.set(false);
        delay(2);
    }
    sdio.out();
    sdio.set(true);
    le.set(true);
    sck.set(true);
    v
}

fn lcd_read(sck: Pin, sda: Pin, dc: Pin, cs: Pin, c: u8, bits: u32) -> u32 {
    sck.set(false);
    cs.set(false);
    dc.set(false);
    for i in (0..8).rev() {
        sda.set(c >> i & 1 != 0);
        sck.set(true);
        sck.set(false);
    }
    dc.set(true);
    sda.input_pullup();
    let mut v = 0u32;
    for _ in 0..bits {
        sck.set(true);
        v = (v << 1) | sda.get() as u32;
        sck.set(false);
    }
    sda.out();
    sda.set(true);
    cs.set(true);
    sck.set(true);
    dc.set(true);
    v
}

fn show(p: Pin) {
    p.name();
    puts(" ");
}

#[entry]
fn main() -> ! {
    cortex_m::interrupt::disable();
    wr(0xE000_E010, 0);
    for i in 0..8 {
        wr(0xE000_E180 + i * 4, 0xFFFF_FFFF);
    }
    let cfg = rd(CRM + 0x04);
    wr(CRM + 0x04, cfg & !0x3);
    let mut n = 0u32;
    while (rd(CRM + 0x04) >> 2) & 0x3 != 0 && n < 100_000 {
        n += 1;
    }
    wr(CRM + 0x04, rd(CRM + 0x04) & !0x3FF0);
    wr(CRM + 0x14, rd(CRM + 0x14) | (1 << 17) | (1 << 18) | (1 << 19) | (1 << 22));
    wr(CRM + 0x18, rd(CRM + 0x18) | (1 << 14));
    wr(GPIOA, (rd(GPIOA) & !(0xF << 18)) | (0b1010 << 18));
    wr(GPIOA + 0x24, (rd(GPIOA + 0x24) & !(0xFF << 4)) | (0x11 << 4));
    wr(GPIOA + 0x0C, (rd(GPIOA + 0x0C) & !(0x3 << 20)) | (0b01 << 20));
    wr(USART1 + 0x0C, 0);
    wr(USART1 + 0x08, 69);
    wr(USART1 + 0x0C, (1 << 13) | (1 << 3) | (1 << 2));
    let pb0 = pb(0);
    pb0.out();
    pb0.set(true);
    BACKLIGHT.out();
    BACKLIGHT.set(true);

    let mut round = 0u32;
    loop {
        round += 1;
        puts("\r\nUV21DIAG3 round ");
        dec(round);
        puts("\r\n");
        pool_idle();
        ms(300);

        let mut hits = 0u32;
        for (i, &sck) in POOL.iter().enumerate() {
            for (j, &sdio) in POOL.iter().enumerate() {
                if j == i {
                    continue;
                }
                for (k, &le) in POOL.iter().enumerate() {
                    if k == i || k == j {
                        continue;
                    }
                    let v = rf_try(sck, sdio, le);
                    if v != 0xFFFF && v != 0 && hits < 12 {
                        hits += 1;
                        puts("RF hit SCK SDIO LE: ");
                        show(sck);
                        show(sdio);
                        show(le);
                        puts("reg0=");
                        hex16(v);
                        puts("\r\n");
                    }
                }
            }
        }
        puts("RF search done, hits ");
        dec(hits);
        puts("\r\n");

        pool_idle();
        ms(200);
        hits = 0;
        for (i, &sck) in POOL.iter().enumerate() {
            for (j, &sda) in POOL.iter().enumerate() {
                if j == i {
                    continue;
                }
                for (k, &dc) in POOL.iter().enumerate() {
                    if k == i || k == j {
                        continue;
                    }
                    for (l, &cs) in POOL.iter().enumerate() {
                        if l == i || l == j || l == k {
                            continue;
                        }
                        let id = lcd_read(sck, sda, dc, cs, 0x04, 25) & 0xFF_FFFF;
                        if id == 0 || id == 0xFF_FFFF {
                            continue;
                        }
                        let id1 = lcd_read(sck, sda, dc, cs, 0xDA, 9) & 0xFF;
                        let again = lcd_read(sck, sda, dc, cs, 0x04, 25) & 0xFF_FFFF;
                        if again == id && hits < 16 {
                            hits += 1;
                            puts("LCD hit SCK SDA DC CS: ");
                            show(sck);
                            show(sda);
                            show(dc);
                            show(cs);
                            puts("id=");
                            hex16(id >> 16);
                            hex16(id & 0xFFFF);
                            puts(" id1=");
                            hex16(id1);
                            puts("\r\n");
                        }
                    }
                }
            }
        }
        puts("LCD search done, hits ");
        dec(hits);
        puts("\r\n");
    }
}
