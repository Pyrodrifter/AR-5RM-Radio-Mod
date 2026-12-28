pub struct Debouncer {
    stable: bool,
    candidate: bool,
    count: u8,
}

impl Debouncer {
    const THRESHOLD: u8 = 4;

    pub fn new(initial: bool) -> Self {
        Debouncer {
            stable: initial,
            candidate: initial,
            count: Self::THRESHOLD,
        }
    }

    pub fn sample(&mut self, raw: bool) -> Option<bool> {
        if raw == self.candidate {
            if self.count < Self::THRESHOLD {
                self.count += 1;
            }
        } else {
            self.candidate = raw;
            self.count = 0;
        }

        if self.count >= Self::THRESHOLD && self.stable != self.candidate {
            self.stable = self.candidate;
            Some(self.stable)
        } else {
            None
        }
    }
}

/// UV-25: a headset plug sliding into the jack drags its contacts across the PTT line,
/// long enough to key the radio. A press has to last before it counts, and longer when
/// one was just too short: the plug is probably still moving. Releases pass at once.
/// From UV-25-Radio-Mod v0.14. Times are in 100 us (`hal::uptime`).
#[cfg(feature = "uv25")]
pub struct PressFilter {
    low_since: Option<u32>,
    pressed: bool,
    bounced_at: Option<u32>,
}

#[cfg(feature = "uv25")]
impl PressFilter {
    /// 40 ms, and `Radio::ptt_held` then watches the line for 40 more.
    const HOLD: u32 = 400;
    const UNSETTLED: u32 = 10_000;
    const HOLD_UNSETTLED: u32 = 4_600;

    pub const fn new() -> Self {
        PressFilter { low_since: None, pressed: false, bounced_at: None }
    }

    /// `edge` is the debounced change, if any: `Some(true)` = the line went low.
    /// Call it every pass, with or without one.
    pub fn step(&mut self, edge: Option<bool>, now: u32) -> Option<bool> {
        match edge {
            Some(true) => self.low_since = Some(now),
            Some(false) => {
                if self.low_since.take().is_some() {
                    self.bounced_at = Some(now);
                }
                if self.pressed {
                    self.pressed = false;
                    return Some(false);
                }
            }
            None => {}
        }
        let since = self.low_since?;
        let hold = match self.bounced_at {
            Some(b) if since.wrapping_sub(b) < Self::UNSETTLED => Self::HOLD_UNSETTLED,
            _ => Self::HOLD,
        };
        if now.wrapping_sub(since) < hold {
            return None;
        }
        self.low_since = None;
        self.bounced_at = None;
        self.pressed = true;
        Some(true)
    }

    /// The press it just reported was no press after all.
    pub fn bounced(&mut self, now: u32) {
        self.pressed = false;
        self.bounced_at = Some(now);
    }
}
