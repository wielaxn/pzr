//! The pan's fractional state.

/// P2: a state closer to the centre than this is set to the centre.
const SETTLED_DISTANCE: f32 = 0.001;

/// The pan's fractional state in zoomed units.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PanState {
	pub x: f32,
	pub y: f32,
}

impl PanState {
	/// P2: the pan every consumer sees, the integer part toward zero.
	pub fn shown(&self) -> (i32, i32) {
		(self.x as i32, self.y as i32)
	}

	/// P1: the state moves `fraction` of the way to `target`.
	pub fn approach(
		&mut self,
		target: (f32, f32),
		fraction: f32,
	) {
		self.x += (target.0 - self.x) * fraction;
		self.y += (target.1 - self.y) * fraction;
	}

	/// P7: the state moves `length` units straight toward `target` (all of the way when it is closer), by integer parts.
	pub fn approach_at_speed(
		&mut self,
		target: (f32, f32),
		length: f32,
	) {
		let (across, down) = (target.0 - self.x, target.1 - self.y);
		let distance = across.hypot(down);
		let (step_x, step_y) = if distance <= length {
			(across, down)
		} else {
			(across / distance * length, down / distance * length)
		};
		self.x = (self.x + step_x).trunc();
		self.y = (self.y + step_y).trunc();
	}

	/// P2: the state moves `fraction` of the way to the centre, and lands on it once closer than 0.001.
	pub fn return_toward_centre(
		&mut self,
		fraction: f32,
	) {
		self.x = settle(self.x - self.x * fraction);
		self.y = settle(self.y - self.y * fraction);
	}

	/// Whether the pan is away from the centre.
	pub fn is_off_centre(&self) -> bool {
		self.x != 0.0 || self.y != 0.0
	}
}

fn settle(value: f32) -> f32 {
	if value.abs() < SETTLED_DISTANCE {
		0.0
	} else {
		value
	}
}
