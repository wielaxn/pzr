//! Zombies stage, before `OnPlayerUpdate`: the player's own update of the timed action it runs (spec timed-actions TA4, TA5; player-interaction PJ2).
//! The player's input stops the action first (PJ5): walking or running by its own input, holding the aim input.

use pz_actors::{CharacterState, InputFacts, LocalPlayer, PathGoal};
use pz_entities::Resources;
use pz_entities::hecs::{Entity, World};
use pz_time::UpdatePacing;

use crate::ecs::lua_thread::{lend_world, with_link};

/// The multiplier an update counts when the game has no pacing to ask.
const STEADY_MULTIPLIER: f32 = 1.0;

/// What the player does by its own input this update, and whether a walk along a route steers it (the player's movement is the route's then, not its own).
fn input_of(
	world: &World,
	player: Entity,
) -> InputFacts {
	let state = world.get::<&CharacterState>(player).map(|state| *state).unwrap_or_default();
	let following_path = world.get::<&PathGoal>(player).is_ok_and(|goal| goal.steering);
	InputFacts {
		moving: state.moving && !following_path,
		following_path,
		running: state.running,
		aiming: state.aiming,
		..InputFacts::default()
	}
}

/// Makes the stop calls the player's input makes, then counts this update's multiplier into the local player's action and calls its Lua callbacks. A
/// game with no player does nothing.
pub fn update_player_action(
	world: &mut World,
	resources: &Resources,
) {
	let player = world.query::<(Entity, &LocalPlayer)>().iter().next().map(|(entity, _)| entity);
	let Some(player) = player else {
		return;
	};
	let input = input_of(world, player);
	let multiplier = resources.read::<UpdatePacing>().map_or(STEADY_MULTIPLIER, |p| p.raw() as f32);
	lend_world(world, resources, || {
		with_link(|link| link.update_player_action(player, multiplier, input));
	});
}
