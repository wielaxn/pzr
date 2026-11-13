//! Edits recorded during a phase and applied at its end.
//!
//! An update phase reads the world through `&dyn WorldView` and cannot change it, so it records what it wants changed here. At
//! the phase boundary the edits are applied in the order recorded (`docs/design/time-and-determinism.md`: structural changes are
//! deferred). A parallel phase gives each worker its own [`WorldCommands`] and joins them with
//! [`merge_workers`](WorldCommands::merge_workers): worker by worker in slice order, each worker's edits in the order made. If
//! the work was split by a fixed rule (consecutive pieces of a list sorted by chunk, say), the applied order does not depend on
//! the number of workers or on thread timing.

use pz_entities::hecs::Entity;

use super::error::WorldEditError;
use crate::object_state::StateChange;
use crate::terrain::ObjectData;
use crate::view::ObjectState;
use crate::view::{RoomId, SpriteId, SquarePos};

/// Where in a square's list a new object goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListPlace {
	/// After the last object.
	End,
	/// Before the object now at this index (the number of objects means the end).
	Index(usize),
}

/// One change to the world, as a value that can wait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldEdit {
	CreateSquare {
		pos: SquarePos,
	},
	PlaceObject {
		pos: SquarePos,
		at: ListPlace,
		object: ObjectData,
	},
	RemoveObject {
		pos: SquarePos,
		index: usize,
	},
	ReplaceSprite {
		pos: SquarePos,
		index: usize,
		sprite: SpriteId,
	},
	AttachSprite {
		pos: SquarePos,
		index: usize,
		sprite: SpriteId,
	},
	Promote {
		pos: SquarePos,
		index: usize,
	},
	SetObjectState {
		pos: SquarePos,
		index: usize,
		state: ObjectState,
	},
	/// A character, script or rule changes a door, window, curtain or switch under the rules of `ObjectState::after` (a key opens a
	/// locked door, a window smashes, a plank goes on).
	ChangeObject {
		pos: SquarePos,
		index: usize,
		change: StateChange,
	},
	/// Marks a room as having had its roof floors added, so that a player standing over it later adds nothing (cutaway.md C31 a).
	FixRoofRoom {
		room: RoomId,
	},
}

/// What taking an object out of a square gave back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovedObject {
	pub object: ObjectData,
	/// The entity it had. It has been despawned.
	pub entity: Option<Entity>,
}

/// A list of edits to apply later, in the order they were recorded.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorldCommands {
	edits: Vec<WorldEdit>,
}

impl WorldCommands {
	pub fn new() -> WorldCommands {
		WorldCommands::default()
	}

	/// Records an edit. Nothing sees it before the boundary.
	pub fn record(
		&mut self,
		edit: WorldEdit,
	) {
		self.edits.push(edit);
	}

	pub fn len(&self) -> usize {
		self.edits.len()
	}

	pub fn is_empty(&self) -> bool {
		self.edits.is_empty()
	}

	/// The recorded edits, oldest first.
	pub fn edits(&self) -> &[WorldEdit] {
		&self.edits
	}

	/// The join step of a parallel phase: moves every worker's edits to the end of this list, worker by worker in slice order and
	/// each worker's edits in the order made, and empties the workers' lists.
	pub fn merge_workers(
		&mut self,
		workers: &mut [WorldCommands],
	) {
		for worker in workers {
			self.edits.append(&mut worker.edits);
		}
	}

	/// Takes the recorded edits, leaving the list empty.
	pub(crate) fn take(&mut self) -> Vec<WorldEdit> {
		std::mem::take(&mut self.edits)
	}
}

/// An edit that was not applied, with its place in the list and the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusedEdit {
	/// The edit's place in the list that was applied, counting from 0.
	pub number: usize,
	pub edit: WorldEdit,
	pub error: WorldEditError,
}

/// What applying a list of edits did. A refused edit changes nothing and the others carry on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppliedEdits {
	pub applied: usize,
	pub refused: Vec<RefusedEdit>,
}
