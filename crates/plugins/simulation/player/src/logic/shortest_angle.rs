//! The shortest signed angle between two directions, in single-precision radians, and the wrap it is made with (animation-state AS25a).
//!
//! The body's step, the turn flags and the turn nodes' conditions all read this one angle, so they agree on the side at a half turn: the
//! range is half open, from minus pi up to but not including plus pi, and an exact half turn is minus pi (a turn to the negative side).
//! Every step is rounded to single precision.

use std::f32::consts::{PI, TAU};

/// `value` wrapped into 0 up to `range` (a range of 0 or below gives 0).
pub fn wrap(
	value: f32,
	range: f32,
) -> f32 {
	if range <= 0.0 {
		0.0
	} else if value < 0.0 {
		(1.0 - fraction(-value / range)) * range
	} else {
		fraction(value / range) * range
	}
}

fn fraction(value: f32) -> f32 {
	value - value.floor()
}

/// `value` wrapped into `low` up to but not including `high`.
pub fn wrap_between(
	value: f32,
	low: f32,
	high: f32,
) -> f32 {
	low + wrap(value - low, high - low)
}

/// The angle in radians from `from` to `to` the short way round, from minus pi up to but not including plus pi: both wrapped into 0 to 2 pi,
/// subtracted, the difference wrapped into minus pi to plus pi.
pub fn closest(
	from: f32,
	to: f32,
) -> f32 {
	let difference = wrap(to, TAU) - wrap(from, TAU);
	wrap_between(difference, -PI, PI)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn an_exact_half_turn_is_minus_pi_whichever_way_it_is_asked() {
		assert_eq!(closest(0.0, PI), -PI);
		assert_eq!(closest(PI, 0.0), -PI);
		assert_eq!(closest(-PI, 0.0), -PI);
		assert_eq!(closest(0.0, -PI), -PI);
	}

	#[test]
	fn a_turn_one_step_short_of_half_keeps_its_plain_sign() {
		let one_step = f32::EPSILON * 4.0;
		assert!(closest(0.0, PI - one_step) > 0.0);
		assert!(closest(0.0, -(PI - one_step)) < 0.0);
	}

	#[test]
	fn the_short_way_round_goes_through_the_wrap() {
		let degrees = |angle: f32| angle.to_degrees();
		assert!((degrees(closest(170f32.to_radians(), -170f32.to_radians())) - 20.0).abs() < 1e-3);
		assert!((degrees(closest(-170f32.to_radians(), 170f32.to_radians())) + 20.0).abs() < 1e-3);
		assert!((degrees(closest(0.0, 100f32.to_radians())) - 100.0).abs() < 1e-3);
	}

	#[test]
	fn a_body_beyond_minus_pi_is_wrapped_before_the_difference() {
		let body = (-223.03f32).to_radians();
		let wanted = (-45.000004f32).to_radians();
		assert!((closest(body, wanted).to_degrees() - 178.03).abs() < 1e-3);
	}
}
