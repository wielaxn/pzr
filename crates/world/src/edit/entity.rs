//! What a promoted object's entity holds, and how to read it back.
//!
//! A promoted object is an entity of kind `WorldObject` with these two components. Its sprite, kind and attached sprites stay in
//! the chunk; the entity holds what changes while the game runs.

use pz_entities::Entities;

use crate::view::{ObjectRef, ObjectState, SquarePos};

/// Where the object stands. It never moves, so this is also how an entity query finds the objects of a square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacedAt(pub SquarePos);

/// What the object is doing: a door open or closed, a curtain drawn or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrentState(pub ObjectState);

/// The state of an object: its entity's when it has a live one, else the state of an untouched object of its kind.
pub fn object_state_of(entities: &Entities, object: ObjectRef<'_>) -> ObjectState {
	object
		.entity()
		.and_then(|handle| entities.get_by_handle::<CurrentState>(handle).ok())
		.map_or_else(|| ObjectState::default_of(object.kind()), |state| state.0)
}
