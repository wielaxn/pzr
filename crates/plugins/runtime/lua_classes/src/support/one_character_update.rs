//! `player:update()`: one update of a single character.
//!
//! The Characters and Movement stages run their rules over every character. A script that updates one character (the scenario
//! runner does, with one character in the world) must not move the others, so for the length of the update the runner's world
//! holds that character alone and the others wait in a spare world. The character keeps its entity id, so Lua handles to it and
//! to the others stay valid.

use pz_actors::ecs::components::character::Inventory;
use pz_actors::headless::{CharacterHost, HostError};
use pz_entities::hecs::{Entity, NoSuchEntity, World};

/// Runs one update of `character` alone. The clock does not move: a host without the clock plugins has no clock system, and a
/// ticking host moves its clock in its own `step`.
pub fn update_one_character(
	host: &mut CharacterHost,
	character: Entity,
) -> Result<(), HostError> {
	if is_the_only_character(host, character)? {
		host.update_character();
		return Ok(());
	}
	let mut spare = World::new();
	move_entity(&mut host.runner.world, &mut spare, character)?;
	std::mem::swap(&mut host.runner.world, &mut spare);
	host.update_character();
	std::mem::swap(&mut host.runner.world, &mut spare);
	Ok(move_entity(&mut spare, &mut host.runner.world, character)?)
}

/// Whether `character` is the world's only one (then a plain update is a single-character update and nothing needs to move).
fn is_the_only_character(
	host: &CharacterHost,
	character: Entity,
) -> Result<bool, HostError> {
	if !host.runner.world.contains(character) {
		return Err(HostError::NoSuchPart(format!("no character {character:?}")));
	}
	let mut characters = host.runner.world.query::<(Entity, &Inventory)>();
	let others = characters.iter().filter(|(entity, _)| *entity != character);
	Ok(others.take(1).count() == 0)
}

/// Moves one entity, with its parts and its id, from one world to another.
fn move_entity(
	from: &mut World,
	to: &mut World,
	entity: Entity,
) -> Result<(), NoSuchEntity> {
	let parts = from.take(entity)?;
	to.spawn_at(entity, parts);
	Ok(())
}
