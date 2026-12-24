use cortex_m::peripheral::syst::SystClkSource;
use cortex_m::peripheral::SYST;

pub const SYSCLK_HZ: u32 = super::clock::SCLK_HZ;

pub fn ms(syst: &mut SYST, ms: u32) {
    let reload = SYSCLK_HZ / 1000 - 1;
    syst.set_clock_source(SystClkSource::Core);
    syst.set_reload(reload);
    for _ in 0..ms {
        syst.clear_current();
        syst.enable_counter();
        while !syst.has_wrapped() {}
        syst.disable_counter();
    }
}

/// The rest of a 5 ms main-loop round that began at `*last`, asleep if `sleep`.
#[inline(never)]
pub fn pace(syst: &mut SYST, last: &mut u16, sleep: bool) {
    const ROUND: u16 = 50; // of 100 us
    let now = super::uptime::now();
    let spent = now.wrapping_sub(*last);
    if spent >= ROUND {
        *last = now;
        return;
    }
    *last = last.wrapping_add(ROUND);
    syst.set_clock_source(SystClkSource::Core);
    syst.set_reload((ROUND - spent) as u32 * (SYSCLK_HZ / 10_000) - 1);
    syst.clear_current();
    syst.enable_interrupt();
    syst.enable_counter();
    loop {
        // Interrupts off between the check and the sleep: one that comes then
        // still ends the sleep, and runs right after.
        cortex_m::interrupt::disable();
        let done = syst.has_wrapped();
        if !done && sleep {
            cortex_m::asm::wfi();
        }
        unsafe { cortex_m::interrupt::enable() };
        if done {
            break;
        }
    }
    syst.disable_counter();
    syst.disable_interrupt();
}

/// Only there to end the sleep in `pace`.
#[no_mangle]
extern "C" fn SysTick() {}

pub fn us(syst: &mut SYST, us: u32) {
    let cycles_per_us = SYSCLK_HZ / 1_000_000;
    let reload = cycles_per_us.saturating_mul(us).max(1) - 1;
    syst.set_clock_source(SystClkSource::Core);
    syst.set_reload(reload);
    syst.clear_current();
    syst.enable_counter();
    while !syst.has_wrapped() {}
    syst.disable_counter();
}
