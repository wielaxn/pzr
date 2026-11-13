//! One float channel of the climate manager: the natural value the climate works out, and the admin and override values that replace it.

use super::float_channel_id::FloatChannelId;

/// A float channel (spec calendar-climate "Control and reading"): an admin value replaces the natural one at once; an override replaces it by
/// a share (the interpolation); the final value is what the getters answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloatChannel {
	pub id: FloatChannelId,
	internal: f32,
	admin_enabled: bool,
	admin_value: f32,
	override_enabled: bool,
	override_value: f32,
	override_share: f32,
}

impl FloatChannel {
	pub fn new(id: FloatChannelId) -> FloatChannel {
		FloatChannel {
			id,
			internal: 0.0,
			admin_enabled: false,
			admin_value: 0.0,
			override_enabled: false,
			override_value: 0.0,
			override_share: 1.0,
		}
	}

	/// The natural value.
	pub fn internal(&self) -> f32 {
		self.internal
	}

	/// Sets the natural value, held to the channel's range.
	pub fn set_internal(
		&mut self,
		value: f32,
	) {
		self.internal = self.clamped(value);
	}

	fn clamped(
		&self,
		value: f32,
	) -> f32 {
		let (low, high) = self.id.range();
		value.clamp(low, high)
	}

	/// The value the getters answer: the admin value when it is on, else the override's blend with the natural value, else the natural value.
	pub fn final_value(&self) -> f32 {
		if self.admin_enabled {
			return self.admin_value;
		}
		if self.override_enabled {
			return self.internal + (self.override_value - self.internal) * self.override_share;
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

	pub fn admin_value(&self) -> f32 {
		self.admin_value
	}

	pub fn set_admin_value(
		&mut self,
		value: f32,
	) {
		self.admin_value = self.clamped(value);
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

	pub fn override_value(&self) -> f32 {
		self.override_value
	}

	pub fn override_share(&self) -> f32 {
		self.override_share
	}

	/// Sets the override and how much of the way from the natural value to it the final value goes (0 to 1).
	pub fn set_override(
		&mut self,
		value: f32,
		share: f32,
	) {
		self.override_value = self.clamped(value);
		self.override_share = share.clamp(0.0, 1.0);
	}

	/// Switches the admin and the override off.
	pub fn reset_controls(&mut self) {
		self.admin_enabled = false;
		self.override_enabled = false;
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn an_admin_value_replaces_the_natural_one_at_once() {
		let mut channel = FloatChannel::new(FloatChannelId::Temperature);
		channel.set_internal(12.0);
		channel.set_admin_value(33.0);
		assert_eq!(channel.final_value(), 12.0);
		channel.set_admin_enabled(true);
		assert_eq!(channel.final_value(), 33.0);
	}

	#[test]
	fn an_override_of_minus_five_reads_minus_five() {
		let mut channel = FloatChannel::new(FloatChannelId::Temperature);
		channel.set_internal(12.0);
		channel.set_override(-5.0, 1.0);
		channel.set_override_enabled(true);
		assert_eq!(channel.final_value(), -5.0);
	}

	#[test]
	fn a_half_override_is_half_way() {
		let mut channel = FloatChannel::new(FloatChannelId::Temperature);
		channel.set_internal(10.0);
		channel.set_override(20.0, 0.5);
		channel.set_override_enabled(true);
		assert_eq!(channel.final_value(), 15.0);
	}

	#[test]
	fn values_are_held_to_the_channels_range() {
		let mut channel = FloatChannel::new(FloatChannelId::Temperature);
		channel.set_internal(500.0);
		assert_eq!(channel.internal(), 80.0);
		let mut unit = FloatChannel::new(FloatChannelId::Humidity);
		unit.set_internal(-3.0);
		assert_eq!(unit.internal(), 0.0);
	}
}
