//! The raw events a backend collected for this frame.

use std::collections::BTreeMap;

use crate::types::physical_key::PhysicalKey;
use crate::types::raw_event::RawInputEvent;

/// Raw input from the platform systems.
#[derive(Debug, Default)]
pub struct ResourceRawInput {
	/// The events collected since the last frame, in order.
	pub events: Vec<RawInputEvent>,
	/// The current physical state of each input that has been seen.
	pub active_physical_keys: BTreeMap<PhysicalKey, bool>,
}

impl ResourceRawInput {
	/// Whether `key` is down.
	pub fn is_active(
		&self,
		key: PhysicalKey,
	) -> bool {
		self.active_physical_keys.get(&key).copied().unwrap_or(false)
	}
}
