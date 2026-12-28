//! PROBE, part 2: the received signal before the RF chip has made sound of it, read from one pin.

use bf5rh_abi::{Api, AppEvent, AppResult};
use core::ptr::addr_of_mut;
use game_kit::*;

#[path = "../../probe/common.rs"]
mod common;
use common::*;

const HZ: u32 = 108_000_000;
/// CPU cycles for one count of `raw`, when the cycle counter is missing.
const RAW_CYCLES: u32 = 1136;
const BUF: usize = 2048;
static mut MEM: [u8; BUF] = [0; BUF];

struct State {
    full: bool,
    slot: u32,
    swing: u32,
    hz: u32,
    saved: u32,
    wait: u32,
}

const EMPTY: State = State { full: true, slot: 0, swing: 0, hz: 0, saved: 0, wait: 0 };
static mut STATE: State = EMPTY;

fn mem() -> &'static mut [u8; BUF] {
    unsafe { &mut *addr_of_mut!(MEM) }
}

/// Fills `out` with how many of 256 looks at PB1 found it high, one after the other without a
/// gap. Runs from RAM with the interrupts off, so the timing is steady. Returns CPU cycles.
#[inline(never)]
fn raw(out: &mut [u8]) -> u32 {
    wr(0xE000_EDFC, rd(0xE000_EDFC) | 1 << 24);
    wr(0xE000_1000, rd(0xE000_1000) | 1);
    let t = rd(0xE000_1004);
    #[cfg(target_os = "none")]
    unsafe {
        core::arch::asm!("cpsid i");
        for b in out.iter_mut() {
            let mut n = 0u32;
            core::arch::asm!(
                "2:",
                ".rept 8",
                "ldr {v}, [{p}]",
                "ubfx {v}, {v}, #1, #1",
                "add {n}, {v}",
                ".endr",
                "subs {k}, #1",
                "bne 2b",
                v = out(reg) _, p = in(reg) PORTS[1] + IDT, n = inout(reg) n, k = inout(reg) 32u32 => _,
            );
            *b = n.min(255) as u8;
        }
        core::arch::asm!("cpsie i");
    }
    let c = rd(0xE000_1004).wrapping_sub(t);
    if c == 0 { RAW_CYCLES * out.len() as u32 } else { c }
}

/// The swing and the frequency of what `raw` collected.
#[inline(never)]
fn measure(b: &[u8], cycles: u32) -> (u32, u32) {
    let (mut lo, mut hi, mut sum) = (255u8, 0u8, 0u32);
    for &v in b {
        lo = lo.min(v);
        hi = hi.max(v);
        sum += v as u32;
    }
    let n = b.len() as u32;
    let mean = (sum / n) as i32;
    let gap = ((hi - lo) / 8) as i32;
    let (mut up, mut state) = (0u32, false);
    for &v in b {
        let d = v as i32 - mean;
        if state && d < -gap {
            state = false;
        } else if !state && d > gap {
            state = true;
            up += 1;
        }
    }
    ((hi - lo) as u32, up * (HZ / (cycles / n).max(1)) / n)
}

/// The raw signal with the RF chip's gain as it is; `keep` writes it down.
#[inline(never)]
fn signal(api: &Api, s: &mut State, keep: bool) {
    let pb1 = pb1_input();
    let old = chip_pin(0, 13);
    (api.delay_ms)(1);
    let n = if keep { BUF } else { 512 };
    let cycles = raw(&mut mem()[..n]);
    chip_back(old);
    pb1_back(pb1);
    (s.swing, s.hz) = measure(&mem()[..n], cycles);
    if keep && s.slot != 0 {
        let at = s.slot + 0x5000 + s.saved % 3 * 0x1000;
        let head = [0x3157_4152, n as u32, cycles, (api.get_master_freq)(), (api.read_rssi)() as u32, s.saved];
        if save(api, at, &mem()[..]) {
            (api.nor_write)(at + BUF as u32, head.as_ptr() as *const u8, 24);
            s.saved += 1;
        }
    }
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
            KEY_DOWN => return AppResult::Chain(2),
            KEY_UP => return AppResult::Chain(0),
            KEY_MENU => {
                signal(api, s, true);
                numbers(api, s);
            }
            _ => {}
        },
        AppEvent::Tick { dt_100us } => {
            s.wait += dt_100us;
            if s.wait >= 2_500 && !s.full {
                s.wait = 0;
                signal(api, s, false);
                numbers(api, s);
            }
        }
        AppEvent::Draw => {
            if core::mem::replace(&mut s.full, false) {
                page(api, b"RAW SIGNAL", b"MENU SAVE");
                numbers(api, s);
            }
        }
        _ => {}
    }
    AppResult::Continue
}

#[inline(never)]
fn numbers(api: &Api, s: &State) {
    row(api, 30, Line::new().s(b"SWING ").n(api, s.swing).as_bytes());
    row(api, 46, Line::new().s(b"TONE  ").n(api, s.hz).s(b" HZ").as_bytes());
    row(api, 62, Line::new().s(b"SAVED ").n(api, s.saved).as_bytes());
}
