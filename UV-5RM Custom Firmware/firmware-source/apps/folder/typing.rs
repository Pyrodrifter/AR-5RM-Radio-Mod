//! Letters on the number keys, as on an old phone: press again for the next one.

/// How long a key can wait to be pressed again.
const AGAIN: u32 = 10_000;

static KEYS: [&[u8]; 10] =
    [b"0 ", b"1.-/:", b"ABC2", b"DEF3", b"GHI4", b"JKL5", b"MNO6", b"PQRS7", b"TUV8", b"WXYZ9"];

pub struct Typing<const N: usize> {
    text: [u8; N],
    len: usize,
    /// The last key and which of its letters is shown, while it can be pressed again.
    key: u8,
    turn: usize,
    left: u32,
}

impl<const N: usize> Typing<N> {
    pub const fn new() -> Self {
        Typing { text: [0; N], len: 0, key: 0, turn: 0, left: 0 }
    }

    pub fn text(&self) -> &[u8] {
        &self.text[..self.len]
    }

    /// Can the last letter still change?
    pub fn open(&self) -> bool {
        self.left > 0
    }

    pub fn press(&mut self, key: u8) {
        let Some(letters) = KEYS.get(key as usize) else { return };
        if self.left > 0 && self.key == key {
            self.turn = (self.turn + 1) % letters.len();
        } else if self.len < N {
            self.len += 1;
            self.turn = 0;
        } else {
            return;
        }
        self.key = key;
        self.left = AGAIN;
        self.text[self.len - 1] = letters[self.turn];
    }

    pub fn back(&mut self) {
        self.len = self.len.saturating_sub(1);
        self.left = 0;
    }

    /// True when the last letter has just become final.
    pub fn tick(&mut self, dt: u32) -> bool {
        let was = self.left > 0;
        self.left = self.left.saturating_sub(dt);
        was && self.left == 0
    }
}
