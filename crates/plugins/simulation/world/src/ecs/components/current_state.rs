use pz_entities::hecs::World;

use crate::view::{ObjectRef, ObjectState};

/// What the object is doing: a door open or closed, a curtain drawn or not. The editor writes it with the state its chunk keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrentState(pub ObjectState);

/// The state an object's entity holds, `None` for an object with no live entity. It equals what `WorldView::object_state` reads from
/// the chunk whenever the editor made the change.
pub fn entity_state_of(
	entities: &World,
	object: ObjectRef<'_>,
) -> Option<ObjectState> {
	let entity = object.entity()?;
	let state = entities.get::<&CurrentState>(entity).ok()?;
	Some(state.0)
}
