//! PROBE, part 1: looks for parts of the radio that nothing uses yet, and writes down what it
//! finds. Receive only: it never keys the transmitter, only listens on spare pins (weak pull
//! resistors, never driven), and puts every register back. The results go to this app's own slot,
//! 16 KB in, where `probe_read.py` picks them up over the programming cable.

use bf5rh_abi::{Api, AppEvent, AppResult};
use core::ptr::addr_of_mut;
use game_kit::*;

#[path = "../../probe/common.rs"]
mod common;
use common::*;

const ADC: u32 = 0x4001_2400;

/// Pins the radio has no known use for, as (port, pin).
#[cfg(not(uv21r))]
const SPARE: [(usize, u32); 6] = [(1, 1), (0, 11), (0, 12), (2, 14), (3, 0), (3, 1)];
#[cfg(uv21r)]
const SPARE: [(usize, u32); 6] = [(1, 1), (0, 11), (0, 12), (0, 3), (3, 0), (3, 1)];

struct State {
    full: bool,
    slot: u32,
    done: bool,
    /// The raw received signal reaches the processor.
    found: bool,
    edges: u32,
    /// Milliseconds to open with our setting and with the chip's own.
    sql: [u32; 2],
}

const EMPTY: State = State { full: true, slot: 0, done: false, found: false, edges: 0, sql: [0; 2] };
static mut STATE: State = EMPTY;

/// The results as text, written to the memory chip piece by piece.
struct Log<'a> {
    api: &'a Api,
    at: u32,
    n: usize,
    buf: [u8; 128],
}
impl Log<'_> {
    #[inline(never)]
    fn flush(&mut self) {
        (self.api.nor_write)(self.at, self.buf.as_ptr(), self.n as u32);
        self.at += self.n as u32;
        self.n = 0;
    }
    #[inline(never)]
    fn s(&mut self, t: &[u8]) {
        for &b in t {
            self.buf[self.n & 127] = b;
            self.n += 1;
            if self.n == 128 {
                self.flush();
            }
        }
    }
    #[inline(never)]
    fn x(&mut self, v: u32, digits: u32) {
        for i in (0..digits).rev() {
            let d = (v >> (4 * i) & 15) as u8;
            self.s(&[if d < 10 { b'0' + d } else { b'a' + d - 10 }]);
        }
        self.s(b" ");
    }
    #[inline(never)]
    fn n(&mut self, v: u32) {
        let num = Num::new(self.api, v);
        self.s(num.as_bytes());
        self.s(b" ");
    }
}

/// Which input pins of all ports move within about 2 ms.
#[inline(never)]
fn moving() -> [u32; 4] {
    let first = PORTS.map(|p| rd(p + IDT));
    let mut m = [0u32; 4];
    for _ in 0..5_000 {
        for i in 0..4 {
            m[i] |= rd(PORTS[i] + IDT) ^ first[i];
        }
    }
    m
}

/// Edges on PB1 in 65,536 looks (about 6 ms), and how often it was high.
#[inline(never)]
fn edges() -> (u32, u32) {
    let (mut n, mut high) = (0, 0);
    let mut last = rd(PORTS[1] + IDT) >> 1 & 1;
    for _ in 0..65_536 {
        let now = rd(PORTS[1] + IDT) >> 1 & 1;
        n += now ^ last;
        high += now;
        last = now;
    }
    (n, high)
}

/// One analog input: lowest, highest and average of 256 readings.
#[inline(never)]
fn analog(ch: u32) -> (u32, u32, u32) {
    let reg = if ch < 10 { ADC + 0x10 } else { ADC + 0x0C };
    let shift = ch % 10 * 3;
    wr(reg, rd(reg) | 7 << shift);
    let old = rd(ADC + 0x34);
    wr(ADC + 0x34, old & !31 | ch);
    let (mut lo, mut hi, mut sum) = (4095, 0, 0);
    for _ in 0..256 {
        wr(ADC + 8, rd(ADC + 8) | 1 << 22);
        while rd(ADC) & 2 == 0 {}
        let v = rd(ADC + 0x4C) & 4095;
        lo = lo.min(v);
        hi = hi.max(v);
        sum += v;
    }
    wr(ADC + 0x34, old);
    (lo, hi, sum / 256)
}

/// Milliseconds until the chip's squelch result becomes `want`; 1500 = it never did.
#[inline(never)]
fn until(api: &Api, want: u16) -> u32 {
    let t = (api.uptime_100us)();
    loop {
        let ms = (api.uptime_100us)().wrapping_sub(t) / 10;
        if bus::read(0x0C) >> 1 & 1 == want || ms >= 1500 {
            return ms.min(1500);
        }
    }
}

/// How long the squelch takes to open and to close with this delay setting. Needs no signal:
/// it moves the thresholds instead.
#[inline(never)]
fn squelch(api: &Api, delay: u16) -> (u32, u32) {
    let shut = || {
        bus::write(0x78, 0xFFFF);
        bus::write(0x4F, 0);
        bus::write(0x4D, 0xA000);
        bus::write(0x4E, delay & 0xFF00);
    };
    shut();
    until(api, 0);
    (api.delay_ms)(50);
    bus::write(0x4F, 0x7F7F);
    bus::write(0x4D, 0xA0FF);
    bus::write(0x4E, delay | 0xFF);
    bus::write(0x78, 0);
    let open = until(api, 1);
    shut();
    (open, until(api, 0))
}

#[inline(never)]
fn progress(api: &Api, t: &[u8]) {
    let p = pal();
    (api.fill_rect)(8, 60, 150, 12, p.bg);
    text(api, 8, 60, t, p.accent, p.bg, F6);
}

/// Everything that needs no help from the user, in about five seconds.
#[inline(never)]
fn run(api: &Api, s: &mut State) {
    let mut l = Log { api, at: s.slot + 0x4000, n: 0, buf: [0; 128] };
    if s.slot == 0 || !(api.nor_erase_sector)(l.at) {
        return;
    }
    l.s(if cfg!(uv21r) { b"PROBE1 uv21r\n" } else { b"PROBE1 ar5rm\n" });
    progress(api, b"1 PROCESSOR");
    l.s(b"mcu ");
    for a in [0xE004_2000, 0x1FFF_F7E0, 0x4002_201C, CRM, CRM + 4, CRM + 0x14, CRM + 0x18, CRM + 0x1C] {
        l.x(rd(a), 8);
    }
    for i in 0..4 {
        l.s(&[b'\n', b'P', LETTER[i], b' ']);
        for r in [CFGR, PULL, IDT, 0x14, 0x20, MUXH] {
            l.x(rd(PORTS[i] + r), 8);
        }
    }
    // Is there a crystal on PF0 and PF1? The radio runs on the internal clock either way.
    let t = (api.uptime_100us)();
    wr(CRM, rd(CRM) | 1 << 16);
    let mut took = 0;
    while rd(CRM) & 1 << 17 == 0 && took < 500 {
        took = (api.uptime_100us)().wrapping_sub(t);
    }
    let yes = rd(CRM) >> 17 & 1;
    wr(CRM, rd(CRM) & !(1 << 16));
    l.s(b"\ncrystal ");
    l.n(yes);
    l.n(took);

    progress(api, b"2 SPARE PINS");
    for (port, pin) in SPARE {
        let (c, u) = (PORTS[port] + CFGR, PORTS[port] + PULL);
        let old = (rd(c) >> (2 * pin) & 3, rd(u) >> (2 * pin) & 3);
        field(c, pin, 0);
        l.s(&[b'\n', b'p', b'i', b'n', b' ', LETTER[port]]);
        l.n(pin);
        l.x(old.0 << 4 | old.1, 2);
        // Pulled up, pulled down, left alone: 1 0 means that nothing is connected.
        for pull in [1, 2, 0] {
            field(u, pin, pull);
            (api.delay_ms)(2);
            l.n(rd(PORTS[port] + IDT) >> pin & 1);
        }
        field(u, pin, old.1);
        field(c, pin, old.0);
    }

    progress(api, b"3 RADIO CHIP");
    for r in 0..128u8 {
        if r % 16 == 0 {
            l.s(b"\nrf ");
            l.x(r as u32, 2);
        }
        // Reading 5F takes a word out of the modem's queue.
        l.x(if r == 0x5F { 0 } else { bus::read(r) } as u32, 4);
    }

    progress(api, b"4 RAW SIGNAL");
    let pb1 = pb1_input();
    for n in 0..2u32 {
        for code in 0..16u16 {
            let old = chip_pin(n, code);
            (api.delay_ms)(1);
            let m = moving();
            let (e, high) = edges();
            chip_back(old);
            if n == 0 || m != [0; 4] {
                l.s(&[b'\n', b'g', b'p', b'0' + n as u8, b' ']);
                l.n(code as u32);
                for v in m {
                    l.x(v, 4);
                }
                l.n(e);
                l.n(high);
            }
            if n == 0 && code == 13 {
                s.edges = e;
                s.found = e > 5_000;
            }
        }
    }

    progress(api, b"5 ANALOG INPUTS");
    let gp = bus::read(0x33);
    bus::write(0x33, gp | 0x100);
    field(PORTS[1] + CFGR, 1, 3);
    let ctl = rd(ADC + 8);
    wr(ADC + 8, ctl | 1 << 23);
    for on in [false, true] {
        (api.set_monitor)(on);
        (api.delay_ms)(60);
        for ch in [0, 1, 9] {
            let (lo, hi, avg) = analog(ch);
            l.s(b"\nadc ");
            l.n(on as u32);
            for v in [ch, lo, hi, avg] {
                l.n(v);
            }
        }
    }
    (api.set_monitor)(false);
    l.s(b"\ninside ");
    for ch in [16, 17] {
        l.n(analog(ch).2);
    }
    wr(ADC + 8, ctl & !(1 << 22));
    pb1_back(pb1);
    bus::write(0x33, gp);

    progress(api, b"6 SQUELCH SPEED");
    let old = [0x4E, 0x4D, 0x4F, 0x78].map(|r| (r, bus::read(r)));
    for (i, v) in [0x4700, 0x6F00].into_iter().enumerate() {
        let (open, shut) = squelch(api, v);
        s.sql[i] = open;
        l.s(b"\nsquelch ");
        l.x(v as u32, 4);
        l.n(open);
        l.n(shut);
    }
    for (r, v) in old {
        bus::write(r, v);
    }
    l.s(b"\nend\n");
    l.flush();
    s.done = true;
    listen(api);
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            *s = EMPTY;
            s.slot = own_slot(api);
            listen(api);
        }
        AppEvent::Leave => leave(api),
        AppEvent::Key { id, kind: SINGLE } => match id {
            KEY_EXIT => return AppResult::Exit,
            KEY_DOWN => return AppResult::Chain(1),
            KEY_UP => return AppResult::Chain(2),
            KEY_MENU => {
                run(api, s);
                s.full = true;
            }
            _ => {}
        },
        AppEvent::Draw => {
            if core::mem::replace(&mut s.full, false) {
                draw(api, s);
            }
        }
        _ => {}
    }
    AppResult::Continue
}

fn draw(api: &Api, s: &State) {
    page(api, b"PROBE", b"MENU START");
    if s.done {
        row(api, 24, if s.found { b"RAW SIGNAL: YES" } else { b"RAW SIGNAL: NO" });
        row(api, 38, Line::new().s(b"EDGES ").n(api, s.edges).as_bytes());
        row(api, 52, Line::new().s(b"SQUELCH ").n(api, s.sql[0]).s(b" MS").as_bytes());
        row(api, 66, Line::new().s(b"BEFORE  ").n(api, s.sql[1]).s(b" MS").as_bytes());
        row(api, 80, b"SAVED FOR CABLE");
    } else {
        row(api, 24, b"LOOKS FOR HIDDEN");
        row(api, 38, b"PARTS OF THE RADIO");
        row(api, 52, b"IT ONLY RECEIVES");
        if s.slot == 0 {
            row(api, 66, b"CANNOT SAVE");
        }
    }
}
