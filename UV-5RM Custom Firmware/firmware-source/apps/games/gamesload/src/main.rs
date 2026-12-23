//! GAMES: the loader. The menu chains here, and this unpacks the chosen game over itself
//! and starts it. The firmware only loads whole segments, four to a package; this is what
//! lets one package hold fifteen games.
//!
//! The packed format, written by `source-changes/pack_games.py`: a stream of bits, with
//! whole bytes taken from the same stream where they are needed.
//!   0 byte            that byte
//!   1 G byte G        copy: distance (G - 1) * 256 + byte + 1, then length G + 1
//! G is an Elias gamma number: 0 and a bit for each bit after the leading 1, then a 1.
//! A distance that reaches past the start of the game goes on in the shared bytes, which
//! are stored unpacked in GAMES (its menu, this loader and one of the games).
#![no_std]
#![no_main]

use bf5rh_abi::{Api, AppEvent, AppResult};

#[path = "../../request.rs"]
mod request;
use request::Request;

const ARENA: u32 = 0x2000_01D0;

// Nothing is known about the registers' use here (a result pointer may come first), so
// they are all put back before going on. LR still returns to the firmware.
core::arch::global_asm!(
    ".section .entry,\"ax\",%progbits",
    ".global app_entry",
    ".thumb_func",
    "app_entry:",
    "push {{r0-r3}}",
    "ldr r0, =__body_from",
    "ldr r1, =__body",
    "ldr r2, =__body_end",
    "1: ldr r3, [r0], #4",
    "str r3, [r1], #4",
    "cmp r1, r2",
    "blo 1b",
    "dsb",
    "isb",
    "pop {{r0-r3}}",
    "ldr r12, =unpack",
    "bx r12",
    ".ltorg",
    ".text",
);

extern "C" {
    static __body: u8;
}

struct Bits<'a> {
    api: &'a Api,
    from: u32,
    bits: u32,
}

#[inline(never)]
fn flash(api: &Api, addr: u32) -> u32 {
    let mut b = 0u32;
    (api.nor_read)(addr, &mut b as *mut u32 as *mut u8, 1);
    b
}

impl Bits<'_> {
    #[inline(never)]
    fn byte(&mut self) -> u32 {
        self.from += 1;
        flash(self.api, self.from - 1)
    }

    /// `bits` holds the rest of a byte with a 1 after it, at the top of the low 8 bits.
    #[inline(never)]
    fn bit(&mut self) -> u32 {
        self.bits <<= 1;
        if self.bits & 0xFF == 0 {
            self.bits = self.byte() << 1 | 1;
        }
        self.bits >> 8 & 1
    }

    #[inline(never)]
    fn gamma(&mut self) -> u32 {
        let mut v = 1;
        // Damaged data could go on for ever.
        while v < 0x1_0000 && self.bit() == 0 {
            v = v << 1 | self.bit();
        }
        v
    }
}

#[no_mangle]
pub extern "C" fn unpack(api: &Api, ev: AppEvent) -> AppResult {
    let mut r = Request { from: 0, shared_end: 0, len: 0, back: 0, sum: 0 };
    (api.handoff_read)(&mut r as *mut Request as *mut u8, request::SIZE);
    let mut b = Bits { api, from: r.from, bits: 0x80 };
    let (mut at, mut back, mut left, mut sum) = (ARENA, 0, 0, request::SUM_START);
    while at < &raw const __body as u32 {
        // After the game, its zeroed statics, with nothing of the menu left behind.
        let mut v = 0;
        if at < ARENA + r.len as u32 {
            if left == 0 {
                (back, left) = (0, 1);
                if b.bit() != 0 {
                    back = (b.gamma() - 1 << 8) + b.byte() + 1;
                    left = b.gamma() + 1;
                }
            }
            left -= 1;
            let from = at - back;
            v = if back == 0 {
                b.byte()
            } else if from >= ARENA {
                unsafe { (from as *const u8).read_volatile() as u32 }
            } else {
                flash(api, r.shared_end - (ARENA - from))
            };
        }
        unsafe { (at as *mut u8).write_volatile(v as u8) };
        sum = request::add(sum, v);
        at += 1;
    }
    if sum != r.sum {
        // The menu says what's wrong.
        (api.handoff_write)(&r.back as *const u16 as *const u8, 2);
        return AppResult::Chain(0);
    }
    unsafe {
        core::arch::asm!("dsb", "isb");
        let game: extern "C" fn(&Api, AppEvent) -> AppResult = core::mem::transmute(ARENA | 1);
        game(api, ev)
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
