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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lightning_strikes_about_half_the_slots_with_a_double_flash() {
        let strikes = (0..400).filter(|k| lightning(*k as f32 * 7.0 + 0.01).1.is_some()).count();
        assert!((150..250).contains(&strikes), "{strikes} of 400");
        let k = (0..400).find(|k| lightning(*k as f32 * 7.0).1.is_some()).unwrap() as f32 * 7.0;
        let (first, _) = lightning(k + 0.01);
        let (gap, _) = lightning(k + 0.17);
        let (second, _) = lightning(k + 0.19);
        assert!(first > 0.8 && second > gap, "{first} {gap} {second}");
    }
}
