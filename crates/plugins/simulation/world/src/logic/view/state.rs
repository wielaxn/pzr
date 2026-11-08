//! Small value types of the world's reading and loading calls.

use super::area::ChunkPos;
use crate::erosion::{ErosionSetup, ErosionSwitches, StartDate};
pub use crate::object_state::ObjectState;

/// How the world was set up: what a save or a sidecar records about it.
#[derive(Debug, Clone)]
pub struct WorldSetup {
	/// The `Map` setting that chose the map folders (map-files D1).
	pub map_setting: String,
	pub erosion: ErosionSetup,
}

/// Whether erosion works in this world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErosionStatus {
	Active {
		clock: i32,
		start: StartDate,
		switches: ErosionSwitches,
	},
	/// It cannot start (the draw table is missing): the world carries no erosion objects and says why.
	Unavailable {
		reason: String,
	},
}

/// A cell of the map, as far as the folders say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellInfo {
	pub room_count: usize,
	pub building_count: usize,
}

/// What `ensure_area` made.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LoadReport {
	/// The chunks made by this call, in the order they were made.
	pub made: Vec<ChunkPos>,
}

/// What `release_unreferenced` dropped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReleaseReport {
	pub released: Vec<ChunkPos>,
}
