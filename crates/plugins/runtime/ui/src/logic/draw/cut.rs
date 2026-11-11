//! Whole-pixel arithmetic of the draw calls (spec/ui/drawing.md D2, D8).

/// Removes the fraction toward zero: -0.5 becomes 0, 10.9 becomes 10, -10.9 becomes -10. A number that is not a number becomes 0 and a
/// number beyond the range of a 32-bit integer clamps to its limit.
pub fn cut(value: f64) -> i32 {
	if value.is_nan() {
		return 0;
	}
	value.trunc().clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32
}

/// `cut` of a 32-bit float product, the way the engine multiplies: the product is rounded to a 32-bit float first.
pub fn cut_product(
	a: f64,
	b: f64,
) -> i32 {
	cut(f64::from(a as f32 * b as f32))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_fraction_is_removed_toward_zero() {
		assert_eq!(cut(-0.5), 0);
		assert_eq!(cut(10.9), 10);
		assert_eq!(cut(-10.9), -10);
		assert_eq!(cut(f64::NAN), 0);
		assert_eq!(cut(1e20), i32::MAX);
		assert_eq!(cut(-1e20), i32::MIN);
	}
}
