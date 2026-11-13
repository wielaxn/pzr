//! Zombies stage, the first of the moving objects' events: `OnPlayerUpdate(player)` after the player's own update (live-start LS21 step 4).

use pz_actors::LocalPlayer;
use pz_actors::placement::Position;
use pz_entities::Resources;
use pz_entities::hecs::World;

use crate::ecs::lua_thread::{fire_now, with_link};

const EVENT: &str = "OnPlayerUpdate";

/// Tells the Lua where the player stands, then fires the event for the local player the Lua knows; a game with no player fires nothing.
pub fn fire_player_update(
	world: &mut World,
	resources: &Resources,
) {
	let place = world.query::<(&Position, &LocalPlayer)>().iter().next().map(|(place, _)| *place);
	let player = with_link(|link| {
		if let Some(place) = &place {
			link.set_player_place(place);
		}
		link.player().cloned()
	})
	.flatten();
	if let Some(player) = player {
		fire_now(world, resources, EVENT, &[player]);
	}
}
