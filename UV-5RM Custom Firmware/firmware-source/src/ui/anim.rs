//! The startup animation the CPS can load, shown in place of the still
//! picture. The format is in `source-changes/STARTUP_ANIMATION.md`.

use embedded_graphics::pixelcolor::raw::RawU16;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;

/// Its region in physical flash. Apps may not write there.
pub const BASE: u32 = 0x1C5000;
pub const END: u32 = 0x1EF000;
pub const HEADER: u32 = BASE + 0xE00;
const FRAMES: u32 = BASE + 0x1000;
const CHUNK: u32 = 512;

const WIDTH: usize = 160;
const HEIGHT: u8 = 128;

/// Where the CPS's chunk goes, if it is a whole one inside the region.
pub fn chunk_addr(chunk: u16, len: usize) -> Option<u32> {
    let addr = BASE + chunk as u32 * CHUNK;
    (addr < END && len == CHUNK as usize).then_some(addr)
}

/// Plays it a line and 10 ms at a time, so that the boot tune can go on
/// meanwhile.
pub struct Player {
    frames: u8,
    /// In 10 ms units, like `time`.
    frame_time: u8,
    plays: u8,
    scale: u8,
    frame: u8,
    /// The next line to draw; `HEIGHT` once the frame is complete.
    line: u8,
    time: u8,
    palette: [u8; 32],
}

impl Player {
    /// `None` unless `header` describes an animation this firmware can play.
    pub fn new(header: &[u8; 8]) -> Option<Player> {
        let [b'A', b'N', b'M', b'1', frames, frame_time, plays, scale] = *header else {
            return None;
        };
        let most = match scale {
            1 => 16,
            2 => 64,
            _ => return None,
        };
        if !(1..=most).contains(&frames) || !(3..=200).contains(&frame_time) || !(1..=10).contains(&plays) {
            return None;
        }
        Some(Player { frames, frame_time, plays, scale, frame: 0, line: 0, time: 0, palette: [0; 32] })
    }

    /// Draws the frame's next line. False if there is none left.
    pub fn draw_line<D>(&mut self, lcd: &mut D, read: &mut dyn FnMut(u32, &mut [u8])) -> bool
    where
        D: DrawTarget<Color = Rgb565>,
    {
        if self.line >= HEIGHT {
            return false;
        }
        let frame = self.frame as u32;
        if self.line == 0 {
            read(BASE + frame * 32, &mut self.palette);
        }
        let shift = self.scale - 1;
        let mut row = [0u8; WIDTH / 2];
        let row = &mut row[..WIDTH / 2 >> shift];
        let rows_before = frame * (HEIGHT >> shift) as u32 + (self.line >> shift) as u32;
        read(FRAMES + rows_before * row.len() as u32, row);
        let pixels = (0..WIDTH).map(|x| {
            let x = x >> shift;
            // The left one of a pair is in the high half.
            let color = (row[x / 2] >> (4 * (!x & 1)) & 15) as usize * 2;
            Rgb565::from(RawU16::new(u16::from_le_bytes([self.palette[color], self.palette[color + 1]])))
        });
        let area = Rectangle::new(Point::new(0, self.line as i32), Size::new(WIDTH as u32, 1));
        lcd.fill_contiguous(&area, pixels).ok();
        self.line += 1;
        true
    }

    /// Another 10 ms went by. False once the last frame has had its time; it
    /// stays on the screen.
    pub fn tick(&mut self) -> bool {
        if self.plays == 0 {
            return false;
        }
        self.time = self.time.saturating_add(1);
        if self.line < HEIGHT || self.time < self.frame_time {
            return true;
        }
        self.frame += 1;
        if self.frame == self.frames {
            self.frame = 0;
            self.plays -= 1;
            if self.plays == 0 {
                return false;
            }
        }
        self.line = 0;
        self.time = 0;
        true
    }
}
