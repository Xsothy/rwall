//! Lightning timing, shared by the flash on screen and the thunder (desktop sound).

/// Lightning on the wallpaper: one chance every 7 s, about half strike, each a double flash.
/// Returns the flash brightness (0..~1.3) at time `t` and which strike it belongs to, so the
/// thunder can follow the very flash you see.
pub fn lightning(t: f32) -> (f32, Option<i64>) {
    let cycle = (t / 7.0).floor();
    let lt = t - cycle * 7.0;
    let c = cycle as i64;
    // splitmix64: a fixed coin toss per 7 s slot
    let mut z = (c as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    if z & 1 == 0 {
        return (0.0, None);
    }
    let second = if lt >= 0.18 { 0.6 * (-(lt - 0.18) * 12.0).exp() } else { 0.0 };
    ((-lt * 9.0).exp() + second, Some(c))
}
