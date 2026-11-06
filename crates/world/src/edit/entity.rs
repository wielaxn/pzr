//! What a promoted object's entity holds, and how to read it back.
//!
//! A promoted object is an entity of kind `WorldObject` with these two components. Its sprite, kind and attached sprites stay in
//! the chunk; the entity holds what changes while the game runs.

use pz_entities::Entities;

use crate::view::{ObjectRef, ObjectState, SquarePos};

/// Where the object stands. It never moves, so this is also how an entity query finds the objects of a square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacedAt(pub SquarePos);

/// What the object is doing: a door open or closed, a curtain drawn or not. The editor writes it with the state its chunk keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrentState(pub ObjectState);

/// The state an object's entity holds, `None` for an object with no live entity. It equals what `WorldView::object_state` reads from the
/// chunk whenever the editor made the change.
pub fn entity_state_of(entities: &Entities, object: ObjectRef<'_>) -> Option<ObjectState> {
	let handle = object.entity()?;
	let state = entities.get_by_handle::<CurrentState>(handle).ok()?;
	Some(state.0)
}
