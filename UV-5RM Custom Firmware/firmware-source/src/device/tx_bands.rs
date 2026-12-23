//! Where the transmitter may be used. Every way to transmit is checked here:
//! PTT, VOX, the TX tone key and apps. The band lock can only narrow it.

/// The bands the factory calibrated (136-174, 220-260 and 400-520 MHz), less
/// the parts that are airband: up to 137 MHz (civil) and from 225 MHz (military).
#[inline(never)]
pub fn may_transmit(freq_hz: u32) -> bool {
    matches!(
        freq_hz,
        137_000_000..=174_000_000 | 220_000_000..=224_999_999 | 400_000_000..=520_000_000
    )
}

// rustc --test src/device/tx_bands.rs
#[cfg(test)]
mod tests {
    use super::may_transmit;

    #[test]
    fn never_on_airband() {
        for hz in (108_000_000..137_000_000).chain(225_000_000..400_000_000).step_by(1_250) {
            assert!(!may_transmit(hz), "{hz}");
        }
        for hz in [121_500_000, 136_000_000, 136_975_000, 136_999_999, 225_000_000, 243_000_000, 259_999_999, 399_999_999] {
            assert!(!may_transmit(hz), "{hz}");
        }
    }

    #[test]
    fn still_on_the_rest() {
        for hz in [137_000_000, 145_500_000, 156_800_000, 174_000_000, 223_500_000, 400_000_000, 446_006_250, 520_000_000] {
            assert!(may_transmit(hz), "{hz}");
        }
        for hz in [0, 27_000_000, 174_000_001, 219_999_999, 520_000_001, u32::MAX] {
            assert!(!may_transmit(hz), "{hz}");
        }
    }
}
