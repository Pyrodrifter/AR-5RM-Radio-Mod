const ADDRESS_LEN: usize = 7;
const MAX_ADDRESSES: usize = 10;
const MAX_INFO: usize = 256;
const MAX_FRAME: usize = MAX_ADDRESSES * ADDRESS_LEN + 2 + MAX_INFO + 2;

pub struct Packet<'a> {
    pub source: &'a [u8],
    pub destination: &'a [u8],
    pub info: &'a [u8],
}

impl<'a> Packet<'a> {
    fn parse(frame: &'a [u8]) -> Option<Self> {
        let payload = frame.get(..frame.len().checked_sub(2)?)?;
        let fcs = u16::from_le_bytes([frame[payload.len()], frame[payload.len() + 1]]);
        if crc(payload) != fcs {
            return None;
        }
        let mut addresses = payload.chunks_exact(ADDRESS_LEN);
        let destination = addresses.next()?;
        let source = addresses.next()?;
        if destination[6] & 1 != 0 {
            return None;
        }
        let mut end = 2 * ADDRESS_LEN;
        let mut last = source;
        while last[6] & 1 == 0 {
            if end == MAX_ADDRESSES * ADDRESS_LEN {
                return None;
            }
            last = addresses.next()?;
            end += ADDRESS_LEN;
        }
        let [0x03, 0xF0, info @ ..] = payload.get(end..)? else {
            return None;
        };
        if info.is_empty() || info.len() > MAX_INFO {
            return None;
        }
        Some(Self {
            source,
            destination,
            info,
        })
    }
}

fn crc(data: &[u8]) -> u16 {
    let mut fcs = 0xFFFFu16;
    for &byte in data {
        fcs ^= u16::from(byte);
        for _ in 0..8 {
            fcs = (fcs >> 1) ^ if fcs & 1 != 0 { 0x8408 } else { 0 };
        }
    }
    !fcs
}

pub struct Decoder {
    previous_level: u8,
    window: u8,
    pending: u8,
    in_frame: bool,
    ones: u8,
    bits: usize,
    frame: [u8; MAX_FRAME],
}

impl Decoder {
    pub const fn new() -> Self {
        Self {
            previous_level: 0,
            window: 0,
            pending: 0,
            in_frame: false,
            ones: 0,
            bits: 0,
            frame: [0; MAX_FRAME],
        }
    }

    pub fn reset(&mut self) {
        self.pending = 0;
        self.window = 0;
        self.in_frame = false;
    }

    pub fn feed_byte(&mut self, byte: u8, mut received: impl FnMut(Packet<'_>)) {
        // The modem packs levels MSB first. The AX.25 octets are LSB first.
        for shift in (0..8).rev() {
            let level = (byte >> shift) & 1;
            let bit = u8::from(level == self.previous_level);
            self.previous_level = level;
            if let Some(packet) = self.feed_bit(bit) {
                received(packet);
            }
        }
    }

    fn feed_bit(&mut self, bit: u8) -> Option<Packet<'_>> {
        // Delay data by eight bits so the closing flag never reaches destuffing.
        self.window |= bit << self.pending;
        self.pending += 1;
        if self.pending < 8 {
            return None;
        }
        if self.window == 0x7E {
            let len = self.bits / 8;
            let complete = self.in_frame && self.bits % 8 == 0;
            self.in_frame = true;
            self.bits = 0;
            self.ones = 0;
            self.window = 0;
            self.pending = 0;
            return if complete {
                Packet::parse(&self.frame[..len])
            } else {
                None
            };
        }

        let data = self.window & 1;
        self.window >>= 1;
        self.pending = 7;
        if !self.in_frame {
            return None;
        }
        if data == 0 {
            let stuffed = self.ones == 5;
            self.ones = 0;
            if stuffed {
                return None;
            }
        } else {
            self.ones += 1;
            if self.ones > 5 {
                self.in_frame = false;
                return None;
            }
        }
        if self.bits == self.frame.len() * 8 {
            self.in_frame = false;
            return None;
        }
        let pos = self.bits % 8;
        let slot = &mut self.frame[self.bits / 8];
        if pos == 0 {
            *slot = 0;
        }
        *slot |= data << pos;
        self.bits += 1;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // NRZI levels recovered from a standard Bell 202 WAV generated and checked
    // with Dire Wolf for N0CALL-7>APRS,WIDE2-1:>5RM APRS RX bench.
    const LEVELS: [u8; 48] = [
        0xFE, 0xFE, 0xD4, 0xAC, 0x93, 0x13, 0x56, 0xA9, 0x50, 0x84, 0xAE, 0xEB, 0x2B, 0x44,
        0xBB, 0x0F, 0x0C, 0xDB, 0x4B, 0x34, 0x91, 0x56, 0x2E, 0x2A, 0xA0, 0xFD, 0x31, 0x6C,
        0xC4, 0xA9, 0x2B, 0x53, 0x6C, 0xEC, 0xA9, 0x6C, 0xA3, 0x56, 0x97, 0x37, 0x78, 0xE8,
        0xA7, 0x65, 0x38, 0x56, 0x80, 0xFF,
    ];

    #[test]
    fn accepts_independent_packet_with_digipeater() {
        for polarity in [0, 0xFF] {
            let mut decoder = Decoder::new();
            let mut received = 0;
            for byte in LEVELS {
                decoder.feed_byte(byte ^ polarity, |packet| {
                    received += 1;
                    assert_eq!(packet.source, &[0x9C, 0x60, 0x86, 0x82, 0x98, 0x98, 0xEE]);
                    assert_eq!(packet.destination, &[0x82, 0xA0, 0xA4, 0xA6, 0x40, 0x40, 0xE0]);
                    assert_eq!(packet.info, b">5RM APRS RX bench\n");
                });
            }
            assert_eq!(received, 1);
        }
    }

    #[test]
    fn rejects_corruption_then_resynchronizes() {
        let mut bad = LEVELS;
        bad[32] ^= 0x20;
        let mut decoder = Decoder::new();
        for byte in bad {
            decoder.feed_byte(byte, |_| panic!("corrupted packet accepted"));
        }
        let mut received = 0;
        for byte in LEVELS {
            decoder.feed_byte(byte, |_| received += 1);
        }
        assert_eq!(received, 1);
    }

    #[test]
    fn matches_crc16_x25_check_value() {
        assert_eq!(crc(b"123456789"), 0x906E);
    }
}
