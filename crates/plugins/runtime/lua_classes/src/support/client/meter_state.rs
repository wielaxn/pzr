use pz_lua::Value;

/// What a vehicle gauge (`VehicleGauge`) holds: its picture, the base and sweep of its needle and the value it shows (spec/ui/widgets-java.md V8).
#[derive(Clone, Debug)]
pub struct GaugeState {
	pub texture: Option<Value>,
	pub needle_x: f32,
	pub needle_y: f32,
	pub min_angle: f32,
	pub max_angle: f32,
	pub needle_width: f32,
	pub value: f32,
}

/// The needle length of a gauge until the Lua sets another (V8).
pub const DEFAULT_NEEDLE_WIDTH: f32 = 45.0;

/// What a round progress bar (`RadialProgressBar`) holds: its picture, its tint and the share it shows (V7).
#[derive(Clone, Debug, Default)]
pub struct RadialBarState {
	pub texture: Option<Value>,
	pub colour: Option<Value>,
	pub value: f32,
}

impl GaugeState {
	/// V8: a value is kept at most 1 and has no lower bound.
	pub fn set_value(
		&mut self,
		value: f32,
	) {
		self.value = value.min(1.0);
	}

	/// V8: the needle's angle in degrees for the value shown.
	pub fn angle(&self) -> f32 {
		if self.min_angle < self.max_angle {
			self.min_angle + (self.max_angle - self.min_angle) * self.value
		} else {
			self.max_angle + (self.max_angle - self.min_angle) * (1.0 - self.value)
		}
	}
}

impl RadialBarState {
	/// V7: a value is limited to 0 to 1.
	pub fn set_value(
		&mut self,
		value: f32,
	) {
		self.value = value.clamp(0.0, 1.0);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn gauge(
		min_angle: f32,
		max_angle: f32,
	) -> GaugeState {
		GaugeState {
			texture: None,
			needle_x: 0.0,
			needle_y: 0.0,
			min_angle,
			max_angle,
			needle_width: DEFAULT_NEEDLE_WIDTH,
			value: 0.0,
		}
	}

	// V8: `setValue(-1)` is accepted and a value above 1 is cut to 1.
	#[test]
	fn a_gauge_value_has_no_lower_bound_and_stops_at_one() {
		let mut gauge = gauge(0.0, 180.0);
		gauge.set_value(-1.0);
		assert_eq!(gauge.value, -1.0);
		gauge.set_value(2.0);
		assert_eq!(gauge.value, 1.0);
	}

	// V8: the needle sweeps from the minimum to the maximum angle, or back when the minimum is the larger.
	#[test]
	fn the_needle_sweeps_between_the_two_angles_in_either_order() {
		let mut up = gauge(0.0, 180.0);
		up.set_value(0.5);
		assert_eq!(up.angle(), 90.0);
		let mut down = gauge(180.0, 0.0);
		down.set_value(1.0);
		assert_eq!(down.angle(), 0.0);
		down.set_value(0.0);
		assert_eq!(down.angle(), -180.0);
	}

	// V7: a round bar's value is limited to 0 to 1.
	#[test]
	fn a_round_bar_value_is_limited_to_zero_and_one() {
		let mut bar = RadialBarState::default();
		bar.set_value(2.0);
		assert_eq!(bar.value, 1.0);
		bar.set_value(-3.0);
		assert_eq!(bar.value, 0.0);
	}
}
