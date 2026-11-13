//! Reading and writing a character's stack of actions in the game's world.

use pz_actors::{ActionId, ActionStack};
use pz_entities::hecs::Entity;
use pz_lua::Exception;

use crate::support::host::{Host, fail};

/// The actions on the character's stack, first the one that runs. A character that has never had an action has none.
pub fn actions_of(
	host: &Host,
	character: Entity,
) -> Result<Vec<ActionId>, Exception> {
	let world = host.world()?;
	Ok(world.part::<ActionStack>(character).map(|stack| stack.0).unwrap_or_default())
}

/// The action that runs now.
pub fn head_of(
	host: &Host,
	character: Entity,
) -> Result<Option<ActionId>, Exception> {
	Ok(actions_of(host, character)?.first().copied())
}

/// Replaces the stack.
pub fn set_actions(
	host: &Host,
	character: Entity,
	actions: Vec<ActionId>,
) -> Result<(), Exception> {
	host.world_mut()?.insert_part(character, ActionStack(actions)).map_err(fail)
}
