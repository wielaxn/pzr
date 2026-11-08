//! A raw input event, as a backend reports it.

use pz_entities::hecs::Entity;

use crate::types::device::DeviceId;
use crate::types::physical_key::PhysicalKey;

/// One change of one physical input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawInputEvent {
	/// The physical input.
	pub physical_input: PhysicalKey,
	/// The state of the input.
	pub pressed: bool,
	/// The analog value.
	pub value: f32,
	/// When the event happened, in milliseconds of the input clock.
	pub timestamp: f64,
	pub device_id: DeviceId,
	/// The window entity that received the input, when a window did.
	pub window: Option<Entity>,
}

impl RawInputEvent {
	/// A button going down or up on a device, with the value a button has (1 pressed, 0 released).
	pub fn button(
		physical_input: PhysicalKey,
		pressed: bool,
		timestamp: f64,
		device_id: DeviceId,
	) -> RawInputEvent {
		RawInputEvent {
			physical_input,
			pressed,
			value: if pressed {
				1.0
			} else {
				0.0
			},
			timestamp,
			device_id,
			window: None,
		}
	}

	/// An analog input moving to `value`.
	pub fn analog(
		physical_input: PhysicalKey,
		value: f32,
		timestamp: f64,
		device_id: DeviceId,
	) -> RawInputEvent {
		RawInputEvent {
			physical_input,
			pressed: true,
			value,
			timestamp,
			device_id,
			window: None,
		}
	}
}
