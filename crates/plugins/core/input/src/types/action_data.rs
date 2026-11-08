//! The state of one action on one device.

use pz_entities::hecs::Entity;

use crate::types::device::DeviceId;

/// The state of a single game action.
#[derive(Debug, Clone, Default)]
pub struct ActionData {
	/// Is the action active (from raw input)?
	pub pressed: bool,
	/// Did it become active in this frame?
	pub just_pressed: bool,
	/// Did it become active at any point of the frame being collected? Kept until the next frame's cleanup.
	pub just_pressed_latched: bool,
	/// Did it stop being active in this frame?
	pub just_released: bool,
	/// Did it stop being active at any point of the frame being collected? Kept until the next frame's cleanup.
	pub just_released_latched: bool,
	/// Presses that gameplay has not taken yet.
	pub unconsumed_presses: u32,
	/// Releases that gameplay has not taken yet.
	pub unconsumed_releases: u32,
	/// The analog value; 0 or 1 for buttons.
	pub value: f32,
	/// For paired axes.
	pub axis_pair: [f32; 2],
	/// Time of the last event that changed this state, in milliseconds of the input clock.
	pub timestamp: f64,
	/// Microseconds from the start of the frame to each state change in it.
	pub subtick_offsets: Vec<u32>,
	pub just_tapped: bool,
	pub unconsumed_taps: u32,
	pub just_double_tapped: bool,
	pub unconsumed_double_taps: u32,
	pub is_holding: bool,
	pub just_started_holding: bool,
	pub unconsumed_hold_starts: u32,
	pub just_stopped_holding: bool,
	pub unconsumed_hold_stops: u32,
	/// The window entity that received the input behind this state.
	pub window: Option<Entity>,
}

/// The device whose value for an action is largest.
#[derive(Debug, Clone, Copy)]
pub struct HighestValueResult {
	pub value: f32,
	pub device_id: DeviceId,
	pub window: Option<Entity>,
}
