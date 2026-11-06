//! Why an edit was refused.

use std::fmt;

use pz_entities::EntityError;

use crate::object_state::ChangeRefused;
use crate::view::{ChunkPos, SquarePos};

/// An edit that changed nothing, and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldEditError {
	/// The square's chunk is not loaded. Edits never make chunks.
	NotLoaded(ChunkPos),
	/// The level is outside what a chunk can hold.
	LevelOutOfRange(SquarePos),
	NoSuchSquare(SquarePos),
	SquareExists(SquarePos),
	NoSuchObject {
		pos: SquarePos,
		index: usize,
	},
	/// The attached sprites of the object are as many as a run can count.
	TooManyAttached {
		pos: SquarePos,
		index: usize,
	},
	/// The rules refused a change of an object's state (a locked door without its key, a plank on a garage door).
	StateRefused {
		pos: SquarePos,
		index: usize,
		reason: ChangeRefused,
	},
	/// The entity of a promoted object could not be reached.
	Entity(EntityError),
}

impl fmt::Display for WorldEditError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			WorldEditError::NotLoaded(chunk) => {
				write!(f, "the chunk ({}, {}) is not loaded", chunk.0, chunk.1)
			}
			WorldEditError::LevelOutOfRange(pos) => write!(f, "{pos} is on a level no chunk holds"),
			WorldEditError::NoSuchSquare(pos) => write!(f, "there is no square at {pos}"),
			WorldEditError::SquareExists(pos) => write!(f, "the square at {pos} already exists"),
			WorldEditError::NoSuchObject { pos, index } => {
				write!(f, "the square at {pos} has no object {index}")
			}
			WorldEditError::TooManyAttached { pos, index } => {
				write!(
					f,
					"object {index} at {pos} has no room for another attached sprite"
				)
			}
			WorldEditError::StateRefused { pos, index, reason } => {
				write!(f, "object {index} at {pos} refused the change: {reason:?}")
			}
			WorldEditError::Entity(error) => write!(f, "{error}"),
		}
	}
}

impl std::error::Error for WorldEditError {}

impl From<EntityError> for WorldEditError {
	fn from(error: EntityError) -> Self {
		WorldEditError::Entity(error)
	}
}
