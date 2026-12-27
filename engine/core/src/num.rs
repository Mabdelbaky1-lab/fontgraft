//! The little arithmetic that `core` does not bring along.
pub fn floor(x: f32) -> f32 {
    let t = x as i32 as f32;
    if t > x {
        t - 1.0
    } else {
        t
    }
}
pub fn round(x: f32) -> f32 {
    floor(x + 0.5)
}
pub fn sqrt(x: f32) -> f32 {
    if x.is_nan() || x <= 0.0 {
        return 0.0;
    }
    let mut r = f32::from_bits((x.to_bits() >> 1) + 0x1FBD_1DF5);
    for _ in 0..3 {
        r = 0.5 * (r + x / r);
    }
    r
}
/// Never stops the program, also when the limits of a damaged font are the wrong way round.
pub fn between(x: f32, a: f32, b: f32) -> f32 {
    x.min(b).max(a)
}
pub fn hypot(x: f32, y: f32) -> f32 {
    sqrt(x * x + y * y)
}
/// Every place in a glyph is kept so small that the way between two of them fits into 16 bits.
pub fn unit(x: f32) -> i16 {
    round(x).clamp(-16000.0, 16000.0) as i16
}
