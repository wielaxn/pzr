//! The ease curve of a weight ramp (spec animation-clips AC13; measured: animation-state AS-E, 21 points to 1e-7).

/// The weight for a ramp that is `x` of the way through (0 to 1): `2 x^2` in the first half and a mirrored curve in the second.
/// A value outside 0 to 1 is clamped.
pub fn ease(x: f32) -> f32 {
	let x = x.clamp(0.0, 1.0);
	if x < 0.5 {
		2.0 * x * x
	} else {
		let remaining = 2.0 - 2.0 * x;
		0.5 + (1.0 - remaining * remaining) / 2.0
	}
}

/// The weight of a node that has been fading for `elapsed` seconds of a `blend_time` seconds fade. A blend time of 0 jumps at once
/// (spec animation-state AS13).
pub fn fade_weight(elapsed: f32, blend_time: f32) -> f32 {
	if blend_time <= 0.0 {
		return 1.0;
	}
	ease(elapsed / blend_time)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The values the stock server's own function returned at x = 0, 0.05, ... 1 (spec animation-state AS-E).
	const MEASURED: [f32; 21] = [
		0.0, 0.005, 0.02, 0.045, 0.08, 0.125, 0.18, 0.245, 0.32, 0.405, 0.5, 0.595, 0.68, 0.755,
		0.82, 0.875, 0.92, 0.955, 0.98, 0.995, 1.0,
	];

	#[test]
	fn the_curve_reproduces_the_measured_table() {
		for (step, measured) in MEASURED.iter().enumerate() {
			let x = step as f32 * 0.05;
			assert!(
				(ease(x) - measured).abs() < 1e-5,
				"x = {x}: {} against {measured}",
				ease(x)
			);
		}
	}

	#[test]
	fn a_zero_blend_time_jumps_at_once() {
		assert_eq!(fade_weight(0.0, 0.0), 1.0);
		assert_eq!(fade_weight(0.1, 0.2), 0.5);
		assert_eq!(fade_weight(5.0, 0.2), 1.0);
	}
}
