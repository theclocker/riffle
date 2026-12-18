//! Checked numeric conversions shared by the geometry code.
//!
//! Every float-to-integer conversion in the crate goes through
//! [`floor_to_u32`], and every narrowing to `f32` through [`to_f32`], so the
//! only casts live here, each with its range argument.

/// Widens a pixel coordinate to an index (saturating on 16-bit targets).
pub(crate) fn to_usize(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

/// A count as `f64`; counts beyond `u32::MAX` (impossible for a page of at
/// most 32,768 x 32,768 cells) saturate.
pub(crate) fn count_to_f64(value: usize) -> f64 {
    u32::try_from(value).map_or_else(|_too_large| f64::from(u32::MAX), f64::from)
}

/// Floors `value` to a `u32`; `None` for NaN and negative values, and
/// values past `u32::MAX` saturate.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is checked to be non-negative and clamped to u32::MAX before the cast"
)]
pub(crate) fn floor_to_u32(value: f64) -> Option<u32> {
    if value.is_nan() || value < 0.0 {
        return None;
    }
    Some(value.floor().min(f64::from(u32::MAX)) as u32)
}

/// Narrows a result (an angle in degrees or a confidence ratio) to `f32`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "angles and score ratios are small; f32 precision (~7 digits) is ample"
)]
pub(crate) const fn to_f32(value: f64) -> f32 {
    value as f32
}

#[cfg(test)]
mod tests {
    use super::{count_to_f64, floor_to_u32, to_f32};

    #[test]
    fn floors_and_rejects_negatives() {
        assert_eq!(floor_to_u32(3.99), Some(3), "floor");
        assert_eq!(floor_to_u32(0.0), Some(0), "zero");
        assert_eq!(floor_to_u32(-0.5), None, "negative");
        assert_eq!(floor_to_u32(f64::NAN), None, "nan");
        assert_eq!(floor_to_u32(1e30), Some(u32::MAX), "saturates");
    }

    #[test]
    fn converts_counts_and_angles() {
        assert!((count_to_f64(12) - 12.0).abs() < f64::EPSILON, "count");
        assert!((to_f32(0.25) - 0.25).abs() < f32::EPSILON, "angle");
    }
}
