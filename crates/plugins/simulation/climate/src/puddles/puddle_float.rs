//! One of the three puddle values, with an admin value that replaces it (`IsoPuddles.getPuddlesFloat`).

/// A value from 0 to 1 with an admin override.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PuddleFloat {
	internal: f32,
	admin_enabled: bool,
	admin_value: f32,
}

impl PuddleFloat {
	pub fn internal(&self) -> f32 {
		self.internal
	}

	pub fn set_internal(
		&mut self,
		value: f32,
	) {
		self.internal = value.clamp(0.0, 1.0);
	}

	/// What the readers see: the admin value when it is on.
	pub fn final_value(&self) -> f32 {
		if self.admin_enabled {
			self.admin_value
		} else {
			self.internal
		}
	}

	pub fn set_admin_value(
		&mut self,
		value: f32,
	) {
		self.admin_value = value.clamp(0.0, 1.0);
	}

	pub fn admin_value(&self) -> f32 {
		self.admin_value
	}

	pub fn set_admin_enabled(
		&mut self,
		enabled: bool,
	) {
		self.admin_enabled = enabled;
	}

	pub fn is_admin_enabled(&self) -> bool {
		self.admin_enabled
	}
}
