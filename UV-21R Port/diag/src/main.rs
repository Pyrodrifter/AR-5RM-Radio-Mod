//! UV-21R bring-up probe, round 5 (round 4 phases 1-2 dropped, RF found on PB5/PB6/PB3). ARMv6-M build, runs from the application slot.
//!
//! Output goes to the cable (USART1 PA9 TX, 115200 8N1) and to the LCD, whose pins
//! round 3 found: SCK PB13, MOSI PB15, DC PC15, CS PB12, RST PB2, backlight PF7.
//! PB0 is held high the whole time (it keeps the radio powered).
//!
//! Phases:
//! 1. FD6818 search: reg 0 read (expect 0x4819) over every SCK/SDIO/LE triple in POOL,
//!    once with the other POOL pins high and once with them low.
//! 2. RDA5807 search: I2C address 0x10 write ACK over every SCL/SDA pair in POOL,
//!    accepted only if a dummy address is NACKed and SDA idles high.
//! 3. Torch: each POOL pin toggles 6 times while its name is on screen.
//! 4. Forever: key matrix scan. All POOL pins are pulled-up inputs; each is driven low in
//!    turn and any other that follows it is a key between the two. Direct inputs
//!    (including PA10, PB14, PC14, PF6) are reported when they change.
//!
//! Never writes the RF chip, FM chip or NOR, never transmits.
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

#[derive(Clone, Copy, PartialEq)]
struct Pin(u32, u8, u8);

impl Pin {
    fn mode(self, m: u32, pull: u32) {
        let s = 2 * self.1 as u32;
        wr(self.0, (rd(self.0) & !(3 << s)) | (m << s));
        wr(self.0 + 0x0C, (rd(self.0 + 0x0C) & !(3 << s)) | (pull << s));
    }
    fn out(self) {
        self.mode(1, 0);
    }
    fn input_pullup(self) {
        self.mode(0, 1);
    }
    fn input_float(self) {
        self.mode(0, 0);
    }
    fn set(self, high: bool) {
        wr(self.0 + if high { 0x18 } else { 0x28 }, 1 << self.1);
    }
    fn get(self) -> bool {
        rd(self.0 + 0x10) & (1 << self.1) != 0
    }
    fn name(self, buf: &mut Text) {
        buf.push(b'P');
        buf.push(self.2);
        buf.num(self.1 as u32);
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
const fn pf(n: u8) -> Pin {
    Pin(GPIOF, n, b'F')
}

// Pins with no known job yet. Left out: NOR PA5-PA8, UART PA9, PTT PA10, power PB0,
// LCD PB2/PB12/PB13/PB15/PC15, side keys PB14/PC14/PF6.
const POOL: [Pin; 23] = [
    pa(0), pa(1), pa(2), pa(3), pa(4), pa(11), pa(12), pa(13), pa(14), pa(15),
    pb(1), pb(3), pb(4), pb(5), pb(6), pb(7), pb(8), pb(9), pb(10), pb(11),
    pc(13), pf(0), pf(1),
];
const KNOWN_KEYS: [Pin; 4] = [pa(10), pb(14), pc(14), pf(6)];

// --- small text buffer, printed to UART and LCD ---
struct Text {
    b: [u8; 40],
    n: usize,
}
impl Text {
    fn new() -> Self {
        Text { b: [b' '; 40], n: 0 }
    }
    fn push(&mut self, c: u8) {
        if self.n < 40 {
            self.b[self.n] = c;
            self.n += 1;
        }
    }
    fn s(&mut self, t: &str) -> &mut Self {
        for c in t.bytes() {
            self.push(c);
        }
        self
    }
    fn num(&mut self, v: u32) {
        if v >= 10 {
            self.push(b'0' + (v / 10 % 10) as u8);
        }
        self.push(b'0' + (v % 10) as u8);
    }
    fn hex(&mut self, v: u32, digits: u32) {
        for i in (0..digits).rev() {
            let d = ((v >> (i * 4)) & 0xF) as u8;
            self.push(if d < 10 { b'0' + d } else { b'A' + d - 10 });
        }
    }
    fn pin(&mut self, p: Pin) -> &mut Self {
        p.name(self);
        self.push(b' ');
        self
    }
    fn uart(&self) {
        for &c in &self.b[..self.n] {
            putc(c);
        }
        putc(b'\r');
        putc(b'\n');
    }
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
fn delay(n: u32) {
    for _ in 0..n {
        cortex_m::asm::nop();
    }
}
fn ms(n: u32) {
    delay(n * 1600);
}

// --- LCD (bit-banged) ---
const L_RST: Pin = pb(8);
const TORCH: Pin = pb(7);
const L_CS: Pin = pb(12);
const L_SCK: Pin = pb(13);
const L_MOSI: Pin = pb(15);
const L_DC: Pin = pc(15);
const BACKLIGHT: Pin = pf(7);
const POWER: Pin = pb(0);

fn spi(b: u8) {
    for i in (0..8).rev() {
        L_MOSI.set(b >> i & 1 != 0);
        L_SCK.set(true);
        L_SCK.set(false);
    }
}
fn lcd_cmd(c: u8, data: &[u8]) {
    L_CS.set(false);
    L_DC.set(false);
    spi(c);
    L_DC.set(true);
    for &d in data {
        spi(d);
    }
    L_CS.set(true);
}
fn lcd_init() {
    for p in [L_RST, L_CS, L_SCK, L_MOSI, L_DC] {
        p.out();
        p.set(true);
    }
    L_SCK.set(false);
    L_RST.set(false);
    ms(20);
    L_RST.set(true);
    ms(150);
    lcd_cmd(0x11, &[]);
    ms(150);
    lcd_cmd(0x3A, &[0x05]);
    lcd_cmd(0x36, &[0x00]);
    lcd_cmd(0x29, &[]);
}
fn lcd_init_no_reset() {
    for p in [L_CS, L_SCK, L_MOSI, L_DC] {
        p.out();
        p.set(true);
    }
    L_SCK.set(false);
    lcd_cmd(0x11, &[]);
    ms(150);
    lcd_cmd(0x3A, &[0x05]);
    lcd_cmd(0x36, &[0x00]);
    lcd_cmd(0x29, &[]);
}

/// Read command with one dummy clock, then 8 data bits on the MOSI line.
fn lcd_read8(c: u8) -> u32 {
    L_CS.set(false);
    L_DC.set(false);
    spi(c);
    L_DC.set(true);
    L_MOSI.input_pullup();
    let mut v = 0u32;
    for _ in 0..9 {
        L_SCK.set(true);
        v = (v << 1) | L_MOSI.get() as u32;
        L_SCK.set(false);
    }
    L_MOSI.out();
    L_CS.set(true);
    v & 0xFF
}

fn fill(x: u32, y: u32, w: u32, h: u32, c: u16) {
    lcd_cmd(0x2A, &[0, x as u8, 0, (x + w - 1) as u8]);
    lcd_cmd(0x2B, &[0, y as u8, 0, (y + h - 1) as u8]);
    L_CS.set(false);
    L_DC.set(false);
    spi(0x2C);
    L_DC.set(true);
    for _ in 0..w * h {
        spi((c >> 8) as u8);
        spi(c as u8);
    }
    L_CS.set(true);
}

const FONT: [(u8, [u8; 5]); 37] = [
    (b'0', [0x3E, 0x51, 0x49, 0x45, 0x3E]), (b'1', [0x00, 0x42, 0x7F, 0x40, 0x00]),
    (b'2', [0x42, 0x61, 0x51, 0x49, 0x46]), (b'3', [0x21, 0x41, 0x45, 0x4B, 0x31]),
    (b'4', [0x18, 0x14, 0x12, 0x7F, 0x10]), (b'5', [0x27, 0x45, 0x45, 0x45, 0x39]),
    (b'6', [0x3C, 0x4A, 0x49, 0x49, 0x30]), (b'7', [0x01, 0x71, 0x09, 0x05, 0x03]),
    (b'8', [0x36, 0x49, 0x49, 0x49, 0x36]), (b'9', [0x06, 0x49, 0x49, 0x29, 0x1E]),
    (b'A', [0x7E, 0x11, 0x11, 0x11, 0x7E]), (b'B', [0x7F, 0x49, 0x49, 0x49, 0x36]),
    (b'C', [0x3E, 0x41, 0x41, 0x41, 0x22]), (b'D', [0x7F, 0x41, 0x41, 0x22, 0x1C]),
    (b'E', [0x7F, 0x49, 0x49, 0x49, 0x41]), (b'F', [0x7F, 0x09, 0x09, 0x09, 0x01]),
    (b'G', [0x3E, 0x41, 0x49, 0x49, 0x7A]), (b'H', [0x7F, 0x08, 0x08, 0x08, 0x7F]),
    (b'I', [0x00, 0x41, 0x7F, 0x41, 0x00]), (b'K', [0x7F, 0x08, 0x14, 0x22, 0x41]),
    (b'L', [0x7F, 0x40, 0x40, 0x40, 0x40]), (b'M', [0x7F, 0x02, 0x0C, 0x02, 0x7F]),
    (b'N', [0x7F, 0x04, 0x08, 0x10, 0x7F]), (b'O', [0x3E, 0x41, 0x41, 0x41, 0x3E]),
    (b'P', [0x7F, 0x09, 0x09, 0x09, 0x06]), (b'R', [0x7F, 0x09, 0x19, 0x29, 0x46]),
    (b'S', [0x46, 0x49, 0x49, 0x49, 0x31]), (b'T', [0x01, 0x01, 0x7F, 0x01, 0x01]),
    (b'U', [0x3F, 0x40, 0x40, 0x40, 0x3F]), (b'W', [0x3F, 0x40, 0x38, 0x40, 0x3F]),
    (b'X', [0x63, 0x14, 0x08, 0x14, 0x63]), (b'Y', [0x07, 0x08, 0x70, 0x08, 0x07]),
    (b':', [0x00, 0x36, 0x36, 0x00, 0x00]), (b'-', [0x08, 0x08, 0x08, 0x08, 0x08]),
    (b'=', [0x14, 0x14, 0x14, 0x14, 0x14]), (b'?', [0x02, 0x01, 0x51, 0x09, 0x06]),
    (b'V', [0x1F, 0x20, 0x40, 0x20, 0x1F]),
];

/// One text line at scale 2 (12 x 16 px per char, 10 chars, 10 lines).
fn line(row: u32, t: &Text, color: u16) {
    let y0 = row * 16;
    fill(0, y0, 128, 16, 0);
    for (i, &c) in t.b[..t.n.min(10)].iter().enumerate() {
        if let Some((_, cols)) = FONT.iter().find(|(k, _)| *k == c) {
            for (cx, &bits) in cols.iter().enumerate() {
                for cy in 0..7 {
                    if bits >> cy & 1 != 0 {
                        fill(i as u32 * 12 + cx as u32 * 2, y0 + 1 + cy * 2, 2, 2, color);
                    }
                }
            }
        }
    }
}
fn show(row: u32, t: &Text, color: u16) {
    t.uart();
    line(row, t, color);
}

const WHITE: u16 = 0xFFFF;
const GREEN: u16 = 0x07E0;
const YELLOW: u16 = 0xFFE0;
const RED: u16 = 0xF800;

// --- FD6818 ---
fn rf_try(sck: Pin, sdio: Pin, le: Pin, rest: bool) -> u32 {
    le.set(true);
    sck.set(false);
    delay(4);
    le.set(false);
    delay(4);
    for i in (0..8).rev() {
        sck.set(false);
        sdio.set(0x80u8 >> i & 1 != 0);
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
    le.set(true);
    delay(2);
    sck.set(rest);
    sdio.set(rest);
    le.set(rest);
    v
}

// --- I2C probe, open drain emulated ---
fn od(p: Pin, high: bool) {
    if high {
        p.input_pullup();
    } else {
        p.out();
        p.set(false);
    }
}
fn i2c_ack(scl: Pin, sda: Pin, addr: u8) -> bool {
    od(scl, true);
    od(sda, true);
    delay(40);
    if !sda.get() || !scl.get() {
        return false;
    }
    od(sda, false);
    delay(20);
    od(scl, false);
    for i in (0..8).rev() {
        od(sda, addr >> i & 1 != 0);
        delay(20);
        od(scl, true);
        delay(20);
        od(scl, false);
    }
    od(sda, true);
    delay(20);
    od(scl, true);
    delay(20);
    let ack = !sda.get();
    od(scl, false);
    od(sda, false);
    delay(20);
    od(scl, true);
    delay(20);
    od(sda, true);
    delay(20);
    ack
}

fn all_pool(f: impl Fn(Pin)) {
    for p in POOL {
        f(p);
    }
}


// --- full I2C transaction helpers (open drain emulated) ---
fn i2c_start(scl: Pin, sda: Pin) {
    od(sda, true);
    od(scl, true);
    delay(20);
    od(sda, false);
    delay(20);
    od(scl, false);
    delay(20);
}
fn i2c_stop(scl: Pin, sda: Pin) {
    od(sda, false);
    delay(20);
    od(scl, true);
    delay(20);
    od(sda, true);
    delay(20);
}
fn i2c_wr(scl: Pin, sda: Pin, b: u8) -> bool {
    for i in (0..8).rev() {
        od(sda, b >> i & 1 != 0);
        delay(20);
        od(scl, true);
        delay(20);
        od(scl, false);
    }
    od(sda, true);
    delay(20);
    od(scl, true);
    delay(20);
    let ack = !sda.get();
    od(scl, false);
    delay(20);
    ack
}
fn i2c_rd(scl: Pin, sda: Pin, ack: bool) -> u8 {
    od(sda, true);
    let mut v = 0u8;
    for _ in 0..8 {
        delay(20);
        od(scl, true);
        delay(20);
        v = (v << 1) | sda.get() as u8;
        od(scl, false);
    }
    od(sda, !ack);
    delay(20);
    od(scl, true);
    delay(20);
    od(scl, false);
    od(sda, true);
    v
}
/// RDA5807 random access (device 0x11): register 0 holds the chip ID 0x58xx.
fn rda_id(scl: Pin, sda: Pin) -> Option<u32> {
    od(scl, true);
    od(sda, true);
    delay(40);
    if !scl.get() || !sda.get() {
        return None;
    }
    i2c_start(scl, sda);
    if !i2c_wr(scl, sda, 0x22) {
        i2c_stop(scl, sda);
        return None;
    }
    let ok = i2c_wr(scl, sda, 0x00);
    i2c_start(scl, sda);
    let ok2 = i2c_wr(scl, sda, 0x23);
    let hi = i2c_rd(scl, sda, true);
    let lo = i2c_rd(scl, sda, false);
    i2c_stop(scl, sda);
    if ok && ok2 {
        Some((hi as u32) << 8 | lo as u32)
    } else {
        None
    }
}

// --- ADC ---
const ADC: u32 = 0x4001_2400;
fn adc_init() {
    wr(CRM + 0x18, rd(CRM + 0x18) | (1 << 9));
    wr(ADC + 0x08, 1);
    delay(1000);
    wr(ADC + 0x08, rd(ADC + 0x08) | (1 << 3));
    while rd(ADC + 0x08) & (1 << 3) != 0 {}
    wr(ADC + 0x08, rd(ADC + 0x08) | (1 << 2));
    while rd(ADC + 0x08) & (1 << 2) != 0 {}
    wr(ADC + 0x08, rd(ADC + 0x08) | (0b111 << 17) | (1 << 20));
    wr(ADC + 0x10, 0x3FFF_FFFF);
}
fn adc_read(ch: u32) -> u32 {
    wr(ADC + 0x34, ch);
    wr(ADC + 0x08, rd(ADC + 0x08) | (1 << 22));
    let mut n = 0;
    while rd(ADC) & (1 << 1) == 0 && n < 100_000 {
        n += 1;
    }
    rd(ADC + 0x4C) & 0xFFF
}
fn analog(p: Pin) {
    let cfg = p.0;
    let s = p.1 as u32 * 2;
    wr(cfg, rd(cfg) | (0b11 << s));
    wr(cfg + 0x0C, rd(cfg + 0x0C) & !(0b11 << s));
}

const CHANS: [(u32, Pin); 9] = [
    (0, pa(0)), (1, pa(1)), (2, pa(2)), (3, pa(3)), (4, pa(4)),
    (5, pa(5)), (6, pa(6)), (7, pa(7)), (9, pb(1)),
];
const MATRIX: [Pin; 4] = [pb(4), pb(9), pb(10), pb(11)];
const DIGI: [Pin; 6] = [pa(10), pb(14), pc(14), pf(6), pa(15), pc(13)];

const FM_SCL: Pin = pa(4);
const FM_SDA: Pin = pb(6);
fn fm_write(regs: &[u16]) -> bool {
    i2c_start(FM_SCL, FM_SDA);
    let mut ok = i2c_wr(FM_SCL, FM_SDA, 0x20);
    for &r in regs {
        ok &= i2c_wr(FM_SCL, FM_SDA, (r >> 8) as u8);
        ok &= i2c_wr(FM_SCL, FM_SDA, r as u8);
    }
    i2c_stop(FM_SCL, FM_SDA);
    ok
}
fn fm_status() -> u32 {
    i2c_start(FM_SCL, FM_SDA);
    i2c_wr(FM_SCL, FM_SDA, 0x21);
    let hi = i2c_rd(FM_SCL, FM_SDA, true);
    let lo = i2c_rd(FM_SCL, FM_SDA, false);
    i2c_stop(FM_SCL, FM_SDA);
    (hi as u32) << 8 | lo as u32
}

fn lcd_pins_out() {
    for p in [L_SCK, L_MOSI, L_DC] {
        p.out();
    }
    L_SCK.set(false);
}

const RF_LE: Pin = pb(3);
const RF_SCK: Pin = pb(5);
const RF_SDA: Pin = pb(6);
fn rf_bits(v: u32, n: u32) {
    for i in (0..n).rev() {
        RF_SCK.set(false);
        RF_SDA.set(v >> i & 1 != 0);
        delay(4);
        RF_SCK.set(true);
        delay(4);
    }
    RF_SCK.set(false);
}
fn rf_write(reg: u8, v: u16) {
    RF_LE.set(false);
    delay(4);
    rf_bits(reg as u32, 8);
    rf_bits(v as u32, 16);
    delay(4);
    RF_LE.set(true);
    delay(4);
}
fn rf_read(reg: u8) -> u32 {
    RF_LE.set(false);
    delay(4);
    rf_bits(reg as u32 | 0x80, 8);
    RF_SDA.input_pullup();
    delay(4);
    let mut v = 0;
    for _ in 0..16 {
        RF_SCK.set(true);
        delay(4);
        v = v << 1 | RF_SDA.get() as u32;
        RF_SCK.set(false);
        delay(4);
    }
    RF_SDA.out();
    RF_LE.set(true);
    v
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
    wr(GPIOA, (rd(GPIOA) & !(0x3 << 18)) | (0b10 << 18));
    wr(GPIOA + 0x24, (rd(GPIOA + 0x24) & !(0xF << 4)) | (0x1 << 4));
    wr(USART1 + 0x0C, 0);
    wr(USART1 + 0x08, 69);
    wr(USART1 + 0x0C, (1 << 13) | (1 << 3));

    let mut boot = [[0u32; 4]; 4];
    for (g, port) in [GPIOA, GPIOB, GPIOC, GPIOF].into_iter().enumerate() {
        for (k, off) in [0x00, 0x0C, 0x10, 0x14].into_iter().enumerate() {
            boot[g][k] = rd(port + off);
        }
    }
    POWER.out();
    POWER.set(true);
    BACKLIGHT.out();
    BACKLIGHT.set(true);
    TORCH.out();
    TORCH.set(false);
    pb(3).out();
    pb(3).set(true);
    lcd_init();
    fill(0, 0, 128, 160, 0);
    show(0, Text::new().s("DIAG15"), WHITE);

    for (g, name) in ["A ", "B ", "C ", "F "].into_iter().enumerate() {
        let mut t = Text::new();
        t.s("BOOT ").s(name);
        t.hex(boot[g][0], 8);
        t.s(" ").hex(boot[g][1], 8);
        t.s(" ").hex(boot[g][2], 4);
        t.s(" ").hex(boot[g][3], 4);
        t.uart();
    }
    pa(15).input_pullup();
    let ptt = pa(10);
    ptt.input_pullup();

    // 1. RF chip GPIO0-6 (REG 0x33: high byte = output disable, low byte = level).
    //    Only this register is written: no synthesizer, no PA.
    RF_LE.set(true);
    RF_LE.out();
    RF_SCK.set(false);
    RF_SCK.out();
    RF_SDA.out();
    let id = rf_read(0x00);
    let r33 = rf_read(0x33);
    let mut t = Text::new();
    t.s("RF ").hex(id, 4);
    t.s(" ").hex(r33, 4);
    show(1, &t, GREEN);
    show(2, Text::new().s("PTT = LED"), YELLOW);
    while ptt.get() {}
    ms(300);
    for g in 0..7u32 {
        for high in [true, false] {
            rf_write(0x33, (!(1u16 << g) & 0xFF) << 8 | if high { 1 << g } else { 0 });
            let back = rf_read(0x33);
            let mut t = Text::new();
            t.s("GPIO").num(g);
            t.s(if high { " HI" } else { " LO" });
            line(2, &t, YELLOW);
            t.s(" ").hex(back, 4);
            t.uart();
            ms(2500);
        }
    }
    rf_write(0x33, r33 as u16);

    // 2. Power latch. Same idle state as the firmware: PA2 as the bootloader
    //    left it (high), LEDs, amp and torch off.
    for p in [pa(13), pa(14), pb(2)] {
        p.set(false);
        p.out();
    }
    // PA8 high, as the firmware keeps it (NOR chip select idle).
    pa(8).set(true);
    pa(8).out();
    show(2, Text::new().s("KNOB OFF"), RED);
    while !pa(15).get() {}
    show(3, Text::new().s("WAIT"), WHITE);
    ms(3000);
    const DROP: [Pin; 26] = [
        pb(0), pa(2), pa(3), pa(11), pa(12), pf(0), pf(1), pb(1), pa(13), pa(14), pb(2),
        pb(3), pb(5), pb(6), pa(4), pb(4), pb(9), pb(10), pb(11), pc(13), pc(14), pb(14),
        pf(6), pa(5), pa(6), pa(7),
    ];
    for p in [pb(0), pa(8)] {
        let mut t = Text::new();
        t.s("DROP ").pin(p);
        show(3, &t, YELLOW);
        ms(20);
        p.set(false);
        ms(2500);
        p.set(true);
        ms(500);
    }
    for p in DROP {
        let mut t = Text::new();
        t.s("DROP ").pin(p);
        show(3, &t, YELLOW);
        ms(20);
        p.set(false);
        p.out();
        ms(1500);
    }
    show(3, Text::new().s("STILL ON"), RED);
    loop {
        cortex_m::asm::nop();
    }
}
