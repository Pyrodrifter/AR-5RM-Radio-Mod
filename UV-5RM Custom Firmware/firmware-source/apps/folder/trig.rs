//! Trigonometry in degrees, good to about 0.001, for apps too small for a math library.

const SIGN: u32 = 1 << 31;
const RAD: f32 = core::f32::consts::PI / 180.0;

/// The chip has no hardware for these numbers. Each kind of comparison is a routine of its
/// own, so everything here goes through this one.
#[inline(never)]
pub fn less(a: f32, b: f32) -> bool {
    a < b
}

/// Without the fraction. `x` is a number an i32 can hold, always: `as i32` would check.
#[inline(never)]
pub fn whole(x: f32) -> i32 {
    debug_assert!(x > -2e9 && x < 2e9);
    unsafe { x.to_int_unchecked() }
}

/// `x` brought into 0..360.
#[inline(never)]
pub fn turn(x: f32) -> f32 {
    let r = x - whole(x / 360.0) as f32 * 360.0;
    if less(r, 0.0) { r + 360.0 } else { r }
}

#[inline(never)]
pub fn sin(x: f32) -> f32 {
    let mut a = turn(x);
    let mut sign = 1.0;
    if !less(a, 180.0) {
        a -= 180.0;
        sign = -1.0;
    }
    if less(90.0, a) {
        a = 180.0 - a;
    }
    let r = a * RAD;
    let q = r * r;
    sign * r * (1.0 - q / 6.0 * (1.0 - q / 20.0 * (1.0 - q / 42.0 * (1.0 - q / 72.0))))
}

pub fn cos(x: f32) -> f32 {
    sin(x + 90.0)
}

pub fn sqrt(x: f32) -> f32 {
    if !less(0.0, x) {
        return 0.0;
    }
    // Halving the exponent gets close; each step then doubles the correct digits.
    let mut y = f32::from_bits((x.to_bits() >> 1) + 0x1FBD_1DF5);
    for _ in 0..3 {
        y = 0.5 * (y + x / y);
    }
    y
}

/// The angle of a point, 0..360 counterclockwise from the x axis.
#[inline(never)]
pub fn atan2(y: f32, x: f32) -> f32 {
    let (ay, ax) = (f32::from_bits(y.to_bits() & !SIGN), f32::from_bits(x.to_bits() & !SIGN));
    let steep = less(ax, ay);
    let (small, big) = if steep { (ax, ay) } else { (ay, ax) };
    if !less(0.0, big) {
        return 0.0;
    }
    let mut z = small / big;
    let mut base = 0.0;
    if less(0.414_213_57, z) {
        z = (z - 1.0) / (z + 1.0);
        base = 45.0;
    }
    let q = z * z;
    let mut a = base + z * (1.0 - q * (1.0 / 3.0 - q * (0.2 - q * (1.0 / 7.0 - q / 9.0)))) / RAD;
    if steep {
        a = 90.0 - a;
    }
    if less(x, 0.0) {
        a = 180.0 - a;
    }
    if less(y, 0.0) { 360.0 - a } else { a }
}

/// 0..180
pub fn acos(x: f32) -> f32 {
    atan2(sqrt(1.0 - x * x), x)
}
