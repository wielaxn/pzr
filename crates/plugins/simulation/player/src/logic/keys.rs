//! The four direction keys to a world direction (spec player-locomotion PL-I1) and to the angle the body is turned to (animation-state AS25a).

use std::f32::consts::PI;

use super::shortest_angle::wrap_between;

/// AS25a (2): the length the key vector is set to before it is turned into the forward direction, walking and with the run or sprint key held.
const WALK_RATE: f32 = 1.95;
const RUN_RATE: f32 = 2.0;

/// AS25a (2): a vector whose squared length is this near 1 is taken as it is, not normalised.
const UNIT_LENGTH_SQUARED_TOLERANCE: f32 = 0.00001;

/// Which of the four direction keys are down.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MoveKeys {
	pub forward: bool,
	pub backward: bool,
	pub left: bool,
	pub right: bool,
}

impl MoveKeys {
	/// The two axes on the screen as (right, down): forward and backward are one axis and forward wins when both are down, left and
	/// right the other and left wins. Each is -1, 0 or 1.
	fn screen_axes(self) -> (f64, f64) {
		let across = if self.left {
			-1.0
		} else if self.right {
			1.0
		} else {
			0.0
		};
		let down = if self.forward {
			-1.0
		} else if self.backward {
			1.0
		} else {
			0.0
		};
		(across, down)
	}

	/// The direction of travel in the world's axes (east, south) as a vector of length 1, or `None` when no key gives one. The screen
	/// directions turn into world directions by `(down + right, down - right)`: forward alone is north-west, right alone north-east,
	/// forward and right together north.
	pub fn world_direction(self) -> Option<(f64, f64)> {
		let (across, down) = self.screen_axes();
		if across == 0.0 && down == 0.0 {
			return None;
		}
		let (east, south) = (down + across, down - across);
		let length = east.hypot(south);
		Some((east / length, south / length))
	}

	/// AS25a (2): the angle in radians the keys turn the body to, single precision all through, from minus pi up to but not including plus pi
	/// (east 0, south a quarter turn), or `None` when no key gives a direction. The key vector (screen axes right and down) is normalised, set
	/// to the walk rate (the run rate with `running`), turned into the world's axes by `(down + right, down - right)` and normalised again.
	pub fn wanted_angle(
		self,
		running: bool,
	) -> Option<f32> {
		let (across, down) = self.screen_axes();
		if across == 0.0 && down == 0.0 {
			return None;
		}
		let (across, down) = normalised(across as f32, down as f32);
		let rate = if running {
			RUN_RATE
		} else {
			WALK_RATE
		};
		let (across, down) = (across * rate, down * rate);
		let (east, south) = normalised(down + across, down - across);
		let angle = f64::from(south).atan2(f64::from(east)) as f32;
		Some(wrap_between(angle, -PI, PI))
	}
}

fn normalised(
	x: f32,
	y: f32,
) -> (f32, f32) {
	let length_squared = x * x + y * y;
	if (1.0 - length_squared).abs() < UNIT_LENGTH_SQUARED_TOLERANCE || length_squared == 0.0 {
		return (x, y);
	}
	let length = length_squared.sqrt();
	(x / length, y / length)
}

#[cfg(test)]
mod tests {
	use std::f32::consts::FRAC_PI_2;

	use super::*;

	fn keys(
		forward: bool,
		backward: bool,
		left: bool,
		right: bool,
	) -> MoveKeys {
		MoveKeys {
			forward,
			backward,
			left,
			right,
		}
	}

	fn degrees(direction: (f64, f64)) -> f64 {
		direction.1.atan2(direction.0).to_degrees().round()
	}

	/// Client-rates G3: W alone is the world's north-west, D north-east, S south-east, A south-west, and the pairs are the four cardinal
	/// directions (W+D north, S+D east, S+A south, W+A west). Angles run from east through south.
	#[test]
	fn the_eight_key_combinations_are_the_eight_world_directions() {
		let table = [
			(keys(true, false, false, false), -135.0),
			(keys(true, false, false, true), -90.0),
			(keys(false, false, false, true), -45.0),
			(keys(false, true, false, true), 0.0),
			(keys(false, true, false, false), 45.0),
			(keys(false, true, true, false), 90.0),
			(keys(false, false, true, false), 135.0),
			(keys(true, false, true, false), 180.0),
		];
		for (pressed, angle) in table {
			let direction = pressed.world_direction().expect("a direction");
			let wanted = angle;
			let got = degrees(direction);
			let off = (got - wanted).abs() % 360.0;
			assert!(off < 1.0 || (360.0 - off) < 1.0, "{pressed:?}: {got} against {wanted}");
			assert!((direction.0.hypot(direction.1) - 1.0).abs() < 1e-12);
		}
	}

	#[test]
	fn forward_beats_backward_and_left_beats_right() {
		let both = keys(true, true, true, true).world_direction().expect("a direction");
		let forward_left = keys(true, false, true, false).world_direction().expect("a direction");
		assert_eq!(both, forward_left);
	}

	/// AS25a (2): the angles of the eight key sets in single-precision radians as the stock's log reproduces them, the rate changing none.
	#[test]
	fn the_wanted_angles_of_the_key_sets_are_the_stocks() {
		let table = [
			(keys(true, false, false, false), -2.3561945_f32),
			(keys(true, false, false, true), -FRAC_PI_2),
			(keys(false, false, false, true), -0.78539824),
			(keys(false, true, false, true), 0.0),
			(keys(false, true, false, false), 0.78539824),
			(keys(false, true, true, false), f32::from_bits(FRAC_PI_2.to_bits() - 1)),
			(keys(false, false, true, false), 2.3561947),
			(keys(true, false, true, false), -PI),
		];
		for (pressed, radians) in table {
			for running in [false, true] {
				assert_eq!(
					pressed.wanted_angle(running),
					Some(radians),
					"{pressed:?} running {running}"
				);
			}
		}
	}

	#[test]
	fn no_key_gives_no_wanted_angle() {
		assert_eq!(MoveKeys::default().wanted_angle(false), None);
	}

	#[test]
	fn no_key_gives_no_direction() {
		assert_eq!(MoveKeys::default().world_direction(), None);
	}
}
