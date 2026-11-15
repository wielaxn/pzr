use pz_lua::Value;

/// What a radial menu (`RadialMenu`) holds that the Lua sets: its radii, its slices and the controller it listens to (spec/ui/windows-and-widgets.md W16, W17).
#[derive(Clone, Debug, Default)]
pub struct RadialMenuState {
	pub inner_radius: f32,
	pub outer_radius: f32,
	pub slices: Vec<Slice>,
	/// The controller the menu is bound to; -1 for none.
	pub joypad: i32,
}

/// One slice: the text and the picture the Lua gave it (either may be absent).
#[derive(Clone, Debug, Default)]
pub struct Slice {
	pub text: Option<String>,
	pub texture: Option<Value>,
}

/// W17: the fewest slices the angles are divided by.
const FEWEST_DIVISIONS: usize = 2;

impl RadialMenuState {
	/// W17: the slice under a point given relative to the menu, or -1 when the point is not between the inner and outer radius.
	pub fn slice_at(
		&self,
		width: f32,
		height: f32,
		x: f32,
		y: f32,
	) -> i32 {
		let (dx, dy) = (f64::from(x - width / 2.0), f64::from(y - height / 2.0));
		let distance = dx.hypot(dy);
		if distance < f64::from(self.inner_radius) || distance > f64::from(self.outer_radius) {
			return -1;
		}
		let angle = dy.atan2(dx).to_degrees() + 180.0;
		self.slice_at_angle(angle)
	}

	/// W17: the slice at an angle in degrees (0 at the left, growing clockwise on the screen).
	pub fn slice_at_angle(
		&self,
		angle: f64,
	) -> i32 {
		let divisions = self.slices.len().max(FEWEST_DIVISIONS) as f64;
		let slice_angle = 360.0 / divisions;
		let start = 90.0 - 180.0 / divisions;
		let angle = if angle < start {
			angle + 360.0
		} else {
			angle
		};
		((angle - start) / slice_angle).floor() as i32
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn menu(slices: usize) -> RadialMenuState {
		RadialMenuState {
			inner_radius: 20.0,
			outer_radius: 100.0,
			slices: vec![Slice::default(); slices],
			joypad: -1,
		}
	}

	// W17: four slices are 90 degrees wide; the first is the one above the centre and they follow clockwise on the screen.
	#[test]
	fn four_slices_run_clockwise_from_the_top() {
		let menu = menu(4);
		assert_eq!(menu.slice_at(200.0, 200.0, 100.0, 100.0 - 50.0), 0);
		assert_eq!(menu.slice_at(200.0, 200.0, 100.0 + 50.0, 100.0), 1);
		assert_eq!(menu.slice_at(200.0, 200.0, 100.0, 100.0 + 50.0), 2);
		assert_eq!(menu.slice_at(200.0, 200.0, 100.0 - 50.0, 100.0), 3);
	}

	// W17: the point must be between the radii.
	#[test]
	fn a_point_in_the_hole_or_outside_the_ring_is_no_slice() {
		let menu = menu(4);
		assert_eq!(menu.slice_at(200.0, 200.0, 105.0, 100.0), -1);
		assert_eq!(menu.slice_at(200.0, 200.0, 100.0, -20.0), -1);
	}
}
