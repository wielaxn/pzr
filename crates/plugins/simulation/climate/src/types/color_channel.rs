//! A colour channel of the climate manager (the global light colour and the new fog colour): the natural colour and the admin and override
//! colours that replace it.

use super::color_info::ColorInfo;

/// A colour channel with the controls of a float channel.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ColorChannel {
	internal: ColorInfo,
	admin_enabled: bool,
	admin_value: ColorInfo,
	override_enabled: bool,
	override_value: ColorInfo,
	override_share: f32,
}

impl ColorChannel {
	pub fn internal(&self) -> ColorInfo {
		self.internal
	}

	pub fn set_internal(
		&mut self,
		value: ColorInfo,
	) {
		self.internal = value;
	}

	pub fn final_value(&self) -> ColorInfo {
		if self.admin_enabled {
			return self.admin_value;
		}
		if self.override_enabled {
			return self.internal.blend(self.override_value, self.override_share);
		}
		self.internal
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

	pub fn admin_value(&self) -> ColorInfo {
		self.admin_value
	}

	pub fn admin_value_mut(&mut self) -> &mut ColorInfo {
		&mut self.admin_value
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

	pub fn override_value(&self) -> ColorInfo {
		self.override_value
	}

	pub fn set_override(
		&mut self,
		value: ColorInfo,
		share: f32,
	) {
		self.override_value = value;
		self.override_share = share.clamp(0.0, 1.0);
	}

	pub fn override_share(&self) -> f32 {
		self.override_share
	}
}
