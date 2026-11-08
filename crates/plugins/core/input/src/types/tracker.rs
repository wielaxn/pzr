//! The key of the per-input timing records.

use crate::types::device::DeviceId;
use crate::types::physical_key::PhysicalKey;

/// One physical input on one device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PhysicalInputTrackerKey {
	pub physical_input: PhysicalKey,
	pub device_id: DeviceId,
}
