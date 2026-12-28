//! PROBE, part 3: which pins move when something is pressed or plugged in, and the processor's own
//! sound output.

use bf5rh_abi::{Api, AppEvent, AppResult};
use core::ptr::{addr_of_mut, read_volatile, write_volatile};
use game_kit::*;

#[path = "../../probe/common.rs"]
mod common;
use common::*;

const TMR1: u32 = 0x4001_2C00;
const DMA5: u32 = 0x4002_0058;
const BUF: usize = 64;
static mut MEM: [u8; BUF] = [0; BUF];

struct State {
    sound: bool,
    full: bool,
    wait: u32,
    first: [u32; 4],
    moved: [u32; 4],
    clip: u32,
}

const EMPTY: State = State { sound: false, full: true, wait: 0, first: [0; 4], moved: [0; 4], clip: 0 };
static mut STATE: State = EMPTY;

fn mem() -> &'static mut [u8; BUF] {
    unsafe { &mut *addr_of_mut!(MEM) }
}

/// Reads the memory chip past the firmware, which gives apps its background picture for the
/// addresses where the factory recordings begin.
#[inline(never)]
fn chip_read(at: u32, out: &mut [u8]) {
    const SPI1: u32 = 0x4001_3000;
    let select = 1 << if cfg!(uv21r) { 2 } else { 8 };
    let byte = |b: u32| {
        while rd(SPI1 + 8) & 2 == 0 {}
        unsafe { write_volatile((SPI1 + 12) as *mut u8, b as u8) };
        while rd(SPI1 + 8) & 1 == 0 {}
        unsafe { read_volatile((SPI1 + 12) as *const u8) }
    };
    wr(PORTS[0] + 0x28, select);
    for b in [3, at >> 16, at >> 8, at] {
        byte(b);
    }
    for o in out.iter_mut() {
        *o = byte(0);
    }
    wr(PORTS[0] + 0x18, select);
}

/// The processor's own sound output, PA11: a tone (clip 0) or factory recording `clip` - 1.
#[inline(never)]
fn play(api: &Api, clip: u32) {
    let mut at = [0u32; 2];
    if clip > 0 {
        let mut raw = [0u8; 8];
        chip_read(0xD0000 + (clip - 1) * 8, &mut raw);
        for i in 0..8 {
            at[i / 4] |= (raw[i] as u32) << (8 * (i % 4));
        }
        if at[0] == 0 || at[0] > 40_000 || at[1] > 0x7C000 {
            return;
        }
    }
    (api.set_af_out)(false);
    let pa = PORTS[0];
    let (cfg, mux) = (rd(pa + CFGR), rd(pa + MUXH));
    // Timer 1 also dims the backlight; the firmware sets that up again by itself.
    wr(DMA5, 0);
    wr(CRM + 0x0C, 1 << 11);
    wr(CRM + 0x0C, 0);
    wr(TMR1 + 0x2C, 2199);
    wr(TMR1 + 0x30, 5);
    wr(TMR1 + 0x1C, 0x6800);
    wr(TMR1 + 0x40, 1100);
    wr(TMR1 + 0x20, 1 << 12);
    wr(TMR1 + 0x44, 1 << 15);
    wr(TMR1 + 0x14, 1);
    wr(TMR1, 1);
    wr(pa + MUXH, mux & !(15 << 12) | 2 << 12);
    field(pa + CFGR, 11, 2);
    (api.set_speaker)(true);
    let out = |v: u32| {
        while rd(TMR1 + 0x10) & 1 == 0 {}
        wr(TMR1 + 0x10, 0);
        wr(TMR1 + 0x40, v);
    };
    if clip == 0 {
        for i in 0..8_000u32 {
            out(if i / 4 % 2 == 0 { 900 } else { 1300 });
        }
    } else {
        let (mut value, mut index) = (0i32, 0i32);
        let block = &mut mem()[..64];
        for i in 0..at[0] {
            if i % 64 == 0 {
                chip_read(0xD0000 + at[1] + i, block);
            }
            let b = block[i as usize % 64];
            for d in [b >> 4, b & 15] {
                let step = STEP[index as usize] as i32;
                index = (index + if d & 4 != 0 { (d as i32 & 3) * 2 + 2 } else { -1 }).clamp(0, 58);
                let mut diff = step >> 3;
                if d & 4 != 0 { diff += step }
                if d & 2 != 0 { diff += step >> 1 }
                if d & 1 != 0 { diff += step >> 2 }
                value = (value + if d & 8 != 0 { -diff } else { diff }).clamp(-2048, 2047);
                out((value + 2048) as u32 * 2199 / 4096);
            }
        }
    }
    (api.set_speaker)(false);
    field(pa + CFGR, 11, cfg >> 22 & 3);
    wr(pa + MUXH, mux);
    wr(CRM + 0x0C, 1 << 11);
    wr(CRM + 0x0C, 0);
}

static STEP: [u16; 59] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878,
];

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => {
            *s = EMPTY;
            s.first = PORTS.map(|p| rd(p + IDT));
            listen(api);
        }
        AppEvent::Leave => leave(api),
        AppEvent::Key { id, kind: SINGLE } => {
            match id {
                KEY_EXIT => return AppResult::Exit,
                KEY_DOWN if s.sound => return AppResult::Chain(0),
                KEY_UP if !s.sound => return AppResult::Chain(1),
                KEY_UP | KEY_DOWN => s.sound = !s.sound,
                _ if s.sound => {
                    s.clip = match id {
                        KEY_STAR => s.clip.saturating_sub(1),
                        KEY_POUND => (s.clip + 1).min(122),
                        KEY_MENU => s.clip,
                        n => n as u32,
                    };
                    row(api, 66, Line::new().s(b"CLIP ").n(api, s.clip).as_bytes());
                    play(api, s.clip);
                    return AppResult::Continue;
                }
                KEY_MENU => {}
                _ => return AppResult::Continue,
            }
            s.first = PORTS.map(|p| rd(p + IDT));
            s.moved = [0; 4];
            s.full = true;
        }
        AppEvent::Tick { dt_100us } if !s.sound => {
            for i in 0..4 {
                s.moved[i] |= rd(PORTS[i] + IDT) ^ s.first[i];
            }
            s.wait += dt_100us;
            if s.wait >= 2_500 && !s.full {
                s.wait = 0;
                pins(api, s);
            }
        }
        AppEvent::Draw => {
            if core::mem::replace(&mut s.full, false) {
                if s.sound {
                    page(api, b"OWN SOUND", b"MENU AGAIN");
                    row(api, 24, b"0 TONE 1-9 VOICE");
                    row(api, 38, b"* BACK # NEXT");
                } else {
                    page(api, b"PIN WATCH", b"MENU CLEAR");
                    row(api, 24, b"PINS THAT MOVED");
                }
            }
        }
        _ => {}
    }
    AppResult::Continue
}

#[inline(never)]
fn pins(api: &Api, s: &State) {
let (mut line, mut y, mut room) = (Line::new(), 40, 4);
    for i in 0..4 {
        for pin in 0..16 {
            if s.moved[i] >> pin & 1 != 0 && y < 96 {
                line = line.s(&[LETTER[i]]).n(api, pin).s(b" ");
                room -= 1;
                if room == 0 {
                    row(api, y, line.as_bytes());
                    (line, y, room) = (Line::new(), y + 14, 4);
                }
            }
        }
    }
    if y < 96 {
        row(api, y, line.as_bytes());
    }
}
