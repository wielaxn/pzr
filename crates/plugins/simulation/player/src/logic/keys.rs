//! The four direction keys to a world direction (spec player-locomotion PL-I1).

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
}

#[cfg(test)]
mod tests {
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

	#[test]
	fn no_key_gives_no_direction() {
		assert_eq!(MoveKeys::default().world_direction(), None);
	}
}
