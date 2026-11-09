//! The records a binding is stored as.

use crate::ecs::resources::timing_config::ResourceInputTimingConfig;
use crate::types::action::Action;
use crate::types::physical_key::{Chord, PhysicalKey};

/// The inputs of a two-axis action: analog ones, digital ones, or both.
#[derive(Debug, Clone, Copy, Default)]
pub struct AxisPairBindOptions {
	pub analog_x: Option<PhysicalKey>,
	pub analog_y: Option<PhysicalKey>,
	pub digital_up: Option<PhysicalKey>,
	pub digital_down: Option<PhysicalKey>,
	pub digital_left: Option<PhysicalKey>,
	pub digital_right: Option<PhysicalKey>,
}

/// The inputs of a two-axis action as stored.
#[derive(Debug, Clone, Copy, Default)]
pub struct AxisPairBinding {
	pub x: Option<PhysicalKey>,
	pub y: Option<PhysicalKey>,
	pub right: Option<PhysicalKey>,
	pub left: Option<PhysicalKey>,
	pub up: Option<PhysicalKey>,
	pub down: Option<PhysicalKey>,
}

impl AxisPairBinding {
	/// Whether `key` is one of the inputs.
	pub fn contains(
		&self,
		key: PhysicalKey,
	) -> bool {
		[self.x, self.y, self.up, self.down, self.left, self.right].contains(&Some(key))
	}
}

/// Timing limits of one mapping, replacing the global ones.
#[derive(Debug, Clone, Copy, Default)]
pub struct MappingTimingOverride {
	pub has_override: bool,
	pub max_tap_duration_ms: u32,
	pub min_hold_duration_ms: u32,
	pub max_double_tap_interval_ms: u32,
}

/// A gesture mapping: the action and its own timing, when it has one.
#[derive(Debug, Clone, Copy)]
pub struct MappingDetails {
	pub action: Action,
	pub timing_override: MappingTimingOverride,
}

/// A chord and the action it triggers.
#[derive(Debug, Clone)]
pub struct ChordMapping {
	/// Every key that must be down.
	pub keys: Chord,
	pub action: Action,
	/// The keys the chord takes from their plain bindings while it is active: all of them, or only the main key of a modified key.
	pub taken_keys: Chord,
}

/// Options of a tap, hold or double tap binding.
#[derive(Debug, Clone, Copy, Default)]
pub struct TapHoldOpts {
	pub timing_override: Option<ResourceInputTimingConfig>,
}
