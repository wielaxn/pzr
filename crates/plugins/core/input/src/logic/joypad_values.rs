//! The values of a controller's sticks, triggers and D-pad from one snapshot of its state (spec/ui/joypad.md J1, J3, J5, J7, J9, J10).

/// The buttons of a gamepad in the window library's standard layout (J1).
pub const BUTTON_COUNT: usize = 15;
/// The axes of a gamepad: left stick x and y, right stick x and y, left and right trigger (J1).
pub const AXIS_COUNT: usize = 6;
/// The standard layout's button numbers the rules name.
pub const BUTTON_LEFT_BUMPER: usize = 4;
pub const BUTTON_RIGHT_BUMPER: usize = 5;
/// The dead zone every axis has in the host layer (J1).
pub const DEFAULT_DEAD_ZONE: f32 = 0.2;
/// A trigger or a stick that is past this counts as pressed in the "pressed" tests (J10).
pub const TRIGGER_PRESSED_ABOVE: f32 = 0.7;
/// The factor a stick pushed along a diagonal is multiplied by, at most (J7).
#[allow(clippy::approx_constant, reason = "the spec's number is 1.4142, not the exact root of two")]
const DIAGONAL_BOOST: f32 = 1.4142;
/// The direction of the diagonal, normalised.
const DIAGONAL: f32 = 0.707_106_77;

/// What one controller's state was at the frame's snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct JoypadSnapshot {
	pub connected: bool,
	pub buttons: [bool; BUTTON_COUNT],
	pub axes: [f32; AXIS_COUNT],
	/// The hat as the D-pad's direction: x is -1 for left and 1 for right, y is -1 for up and 1 for down.
	pub pov: (f32, f32),
	pub dead_zones: [f32; AXIS_COUNT],
}

impl Default for JoypadSnapshot {
	/// An empty slot: nothing connected, every value at rest.
	fn default() -> Self {
		JoypadSnapshot {
			connected: false,
			buttons: [false; BUTTON_COUNT],
			axes: [0.0; AXIS_COUNT],
			pov: (0.0, 0.0),
			dead_zones: [DEFAULT_DEAD_ZONE; AXIS_COUNT],
		}
	}
}

/// Which axes make a stick, and whether each component is flipped (J5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StickConfig {
	pub axis_x: usize,
	pub axis_y: usize,
	pub flip_x: bool,
	pub flip_y: bool,
}

/// The left stick's axes (movement) and the right stick's (aiming) as a fresh controller record has them.
pub const MOVEMENT_STICK: StickConfig = StickConfig {
	axis_x: 0,
	axis_y: 1,
	flip_x: false,
	flip_y: false,
};
pub const AIMING_STICK: StickConfig = StickConfig {
	axis_x: 2,
	axis_y: 3,
	flip_x: false,
	flip_y: false,
};

/// The raw stick vector after the dead zone: a vector shorter than the zone is rest, a longer one is rescaled from the zone's edge, and the
/// components are negated where flipped. A controller with fewer axes than the configuration names answers 0 (J7).
pub fn stick_raw(
	snapshot: &JoypadSnapshot,
	stick: StickConfig,
) -> (f32, f32) {
	if !snapshot.connected || stick.axis_x >= AXIS_COUNT || stick.axis_y >= AXIS_COUNT {
		return (0.0, 0.0);
	}
	let (x, y) = (snapshot.axes[stick.axis_x], snapshot.axes[stick.axis_y]);
	let zone = snapshot.dead_zones[stick.axis_x];
	let (x, y) = if zone > 0.0 && zone < 1.0 {
		dead_zoned(x, y, zone)
	} else {
		(x, y)
	};
	(
		if stick.flip_x {
			-x
		} else {
			x
		},
		if stick.flip_y {
			-y
		} else {
			y
		},
	)
}

fn dead_zoned(
	x: f32,
	y: f32,
	zone: f32,
) -> (f32, f32) {
	let length = (x * x + y * y).sqrt();
	if length < zone {
		return (0.0, 0.0);
	}
	let scaled = (length - zone) / (1.0 - zone);
	(x / length * scaled, y / length * scaled)
}

/// The value the Lua reads for a stick's components: the raw values scaled by the squaring factor, which is 1.4142 on a diagonal and 1 on a
/// straight push (J7).
pub fn stick_values(
	snapshot: &JoypadSnapshot,
	stick: StickConfig,
) -> (f32, f32) {
	let (x, y) = stick_raw(snapshot, stick);
	if x == 0.0 || y == 0.0 {
		return (x, y);
	}
	let length = (x * x + y * y).sqrt();
	let (nx, ny) = (x.abs() / length, y.abs() / length);
	let theta = ((nx * DIAGONAL + ny * DIAGONAL).clamp(-1.0, 1.0)).acos();
	let closeness = (1.0 - theta * 4.0 / std::f32::consts::PI).clamp(0.0, 1.0);
	let factor = 1.0 + (DIAGONAL_BOOST - 1.0) * closeness;
	((x * factor).clamp(-1.0, 1.0), (y * factor).clamp(-1.0, 1.0))
}

/// Whether a stick is being applied: the squared length of its values reaches the product of the two dead zones for the movement stick, or
/// the sum of their squares for the aiming one (J9).
pub fn stick_is_applied(
	snapshot: &JoypadSnapshot,
	stick: StickConfig,
	aiming: bool,
) -> bool {
	let (x, y) = stick_values(snapshot, stick);
	let (zone_x, zone_y) = (snapshot.dead_zones[stick.axis_x], snapshot.dead_zones[stick.axis_y]);
	let threshold = if aiming {
		zone_x * zone_x + zone_y * zone_y
	} else {
		zone_x * zone_y
	};
	x * x + y * y >= threshold
}

/// A trigger's value from -1 (rest) to 1 (fully pressed): with no such axis it is 1 while the same side's bumper is down and -1 otherwise
/// (J10).
pub fn trigger_value(
	snapshot: &JoypadSnapshot,
	axis: usize,
	flipped: bool,
	bumper: usize,
) -> f32 {
	if !snapshot.connected {
		return -1.0;
	}
	if axis >= AXIS_COUNT {
		return if snapshot.buttons[bumper] {
			1.0
		} else {
			-1.0
		};
	}
	let raw = if flipped {
		-snapshot.axes[axis]
	} else {
		snapshot.axes[axis]
	};
	let minimum = -1.0 + snapshot.dead_zones[axis];
	(2.0 * (raw - minimum) / (1.0 - minimum) - 1.0).clamp(-1.0, 1.0)
}

/// The directions of the D-pad read from the hat (J10).
pub fn dpad_from_hat(snapshot: &JoypadSnapshot) -> (bool, bool, bool, bool) {
	let (x, y) = snapshot.pov;
	(y < -0.5, y > 0.5, x < -0.5, x > 0.5)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn with_axes(axes: [f32; AXIS_COUNT]) -> JoypadSnapshot {
		JoypadSnapshot {
			connected: true,
			axes,
			..JoypadSnapshot::default()
		}
	}

	#[test]
	fn a_stick_inside_the_dead_zone_is_at_rest_and_outside_it_is_rescaled() {
		let snapshot = with_axes([0.1, 0.1, 0.0, 0.0, -1.0, -1.0]);
		assert_eq!(stick_raw(&snapshot, MOVEMENT_STICK), (0.0, 0.0));
		let pushed = with_axes([1.0, 0.0, 0.0, 0.0, -1.0, -1.0]);
		assert_eq!(stick_raw(&pushed, MOVEMENT_STICK), (1.0, 0.0));
	}

	#[test]
	fn a_straight_push_keeps_its_value_and_a_diagonal_one_is_multiplied() {
		let straight = with_axes([0.6, 0.0, 0.0, 0.0, -1.0, -1.0]);
		let (x, y) = stick_values(&straight, MOVEMENT_STICK);
		assert!((x - stick_raw(&straight, MOVEMENT_STICK).0).abs() < 1e-6 && y == 0.0);
		let diagonal = with_axes([0.5, 0.5, 0.0, 0.0, -1.0, -1.0]);
		let (raw_x, _) = stick_raw(&diagonal, MOVEMENT_STICK);
		let (x, _) = stick_values(&diagonal, MOVEMENT_STICK);
		assert!((x / raw_x - DIAGONAL_BOOST).abs() < 1e-3, "{x} {raw_x}");
	}

	#[test]
	fn a_trigger_with_no_axis_follows_its_bumper() {
		let mut snapshot = with_axes([0.0; AXIS_COUNT]);
		assert_eq!(trigger_value(&snapshot, 9, false, BUTTON_RIGHT_BUMPER), -1.0);
		snapshot.buttons[BUTTON_RIGHT_BUMPER] = true;
		assert_eq!(trigger_value(&snapshot, 9, false, BUTTON_RIGHT_BUMPER), 1.0);
	}

	#[test]
	fn a_trigger_at_rest_reads_minus_one_and_fully_pressed_reads_one() {
		let rest = with_axes([0.0, 0.0, 0.0, 0.0, -1.0, -1.0]);
		assert_eq!(trigger_value(&rest, 5, false, BUTTON_RIGHT_BUMPER), -1.0);
		let full = with_axes([0.0, 0.0, 0.0, 0.0, -1.0, 1.0]);
		assert_eq!(trigger_value(&full, 5, false, BUTTON_RIGHT_BUMPER), 1.0);
	}

	#[test]
	fn the_hat_gives_the_directions_and_an_empty_slot_is_at_rest() {
		let snapshot = JoypadSnapshot {
			pov: (-1.0, 0.0),
			..JoypadSnapshot::default()
		};
		assert_eq!(dpad_from_hat(&snapshot), (false, false, true, false));
		assert_eq!(stick_values(&JoypadSnapshot::default(), MOVEMENT_STICK), (0.0, 0.0));
		assert!(!stick_is_applied(&JoypadSnapshot::default(), MOVEMENT_STICK, false));
	}
}
