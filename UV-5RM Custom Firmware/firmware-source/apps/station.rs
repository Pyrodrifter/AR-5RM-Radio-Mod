//! Your call sign, grid square and message, typed in DIGITAL and used by its modes and by
//! GPS. They are kept on the radio and go nowhere until you send them.

use bf5rh_abi::Api;

use super::keep;

pub const CALL: usize = 9;
pub const GRID: usize = 6;
pub const MESSAGE: usize = 40;

pub struct Station {
    /// The mark, two spare bytes and the checksum, then the three texts.
    raw: [u8; 64],
}

#[allow(dead_code)]
impl Station {
    pub const fn new() -> Station {
        Station { raw: [0; 64] }
    }

    pub fn load(&mut self, api: &Api) {
        if !keep::load(api, keep::STATION, b'T', &mut self.raw) {
            self.raw = [0; 64];
        }
    }

    pub fn save(&mut self, api: &Api) -> bool {
        self.raw[0] = b'T';
        keep::save(api, keep::STATION, &mut self.raw)
    }

    /// 0 the call sign, 1 the grid square, 2 the message.
    pub fn field(&mut self, i: usize) -> &mut [u8] {
        let (at, len) = [(4, CALL), (13, GRID), (19, MESSAGE)][i];
        &mut self.raw[at..at + len]
    }

    pub fn get(&self, i: usize) -> &[u8] {
        let (at, len) = [(4, CALL), (13, GRID), (19, MESSAGE)][i];
        let f = &self.raw[at..at + len];
        &f[..f.iter().position(|&c| c == 0).unwrap_or(len)]
    }

    pub fn call(&self) -> &[u8] {
        self.get(0)
    }
    pub fn grid(&self) -> &[u8] {
        self.get(1)
    }
    pub fn message(&self) -> &[u8] {
        self.get(2)
    }
}
