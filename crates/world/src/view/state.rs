//! Small value types of the world's reading and loading calls.

use crate::objects::ObjectKind;

use super::area::ChunkPos;
use crate::erosion::{ErosionSetup, ErosionSwitches, StartDate};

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
	Unavailable { reason: String },
}

/// What an object is doing, for the rules that need it (doors and curtains for sight, vision.md V2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectState {
	Plain,
	Door { open: bool },
	Window,
	Curtain { open: bool },
}

impl ObjectState {
	/// The state of an object nobody has touched: the map holds every door closed, and curtains start open
	/// (spec `spec/data/map-files.md` O9, `spec/render/objects.md` R-dooropen).
	pub fn default_of(kind: ObjectKind) -> ObjectState {
		match kind {
			ObjectKind::Door => ObjectState::Door { open: false },
			ObjectKind::Curtain => ObjectState::Curtain { open: true },
			ObjectKind::Window => ObjectState::Window,
			_ => ObjectState::Plain,
		}
	}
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
