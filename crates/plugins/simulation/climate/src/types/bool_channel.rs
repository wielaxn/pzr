//! The boolean channel of the climate manager (whether it snows).

/// A boolean channel with the same controls as a float channel: the natural value, an admin value and an override.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BoolChannel {
	internal: bool,
	admin_enabled: bool,
	admin_value: bool,
	override_enabled: bool,
	override_value: bool,
}

impl BoolChannel {
	pub fn internal(&self) -> bool {
		self.internal
	}

	pub fn set_internal(
		&mut self,
		value: bool,
	) {
		self.internal = value;
	}

	/// The admin value when it is on, else the override when it is on, else the natural value.
	pub fn final_value(&self) -> bool {
		if self.admin_enabled {
			self.admin_value
		} else if self.override_enabled {
			self.override_value
		} else {
			self.internal
		}
	}

	pub fn is_admin_enabled(&self) -> bool {
		self.admin_enabled
	}

	pub fn set_admin_enabled(
		&mut self,
		enabled: bool,
	) {
		self.admin_enabled = enabled;
	}

	pub fn admin_value(&self) -> bool {
		self.admin_value
	}

	pub fn set_admin_value(
		&mut self,
		value: bool,
	) {
		self.admin_value = value;
	}

	pub fn is_override_enabled(&self) -> bool {
		self.override_enabled
	}

	pub fn set_override_enabled(
		&mut self,
		enabled: bool,
	) {
		self.override_enabled = enabled;
	}

	pub fn override_value(&self) -> bool {
		self.override_value
	}

	pub fn set_override(
		&mut self,
		value: bool,
	) {
		self.override_value = value;
	}

	pub fn reset_controls(&mut self) {
		self.admin_enabled = false;
		self.override_enabled = false;
	}
}
