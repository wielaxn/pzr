//! Movement stage: what the ground takes off the walk and run variables, from the square the player's place was on at the end of the
//! previous update (PL-V2, PL-B5, PL-B6).

use pz_actors::logic::movement::ground_speed_penalty;
use pz_actors::placement::Position;
use pz_actors::{LocalPlayer, Surroundings};
use pz_climate::ClimateManager;
use pz_entities::{Query, Res};
use pz_world::Terrain;

use crate::logic::underfoot::ground_at;

/// Runs before the speed variables are worked out and before the update's step moves the place, so the place it reads is where the
/// previous update left the player: the variable of an update follows the square the player stood on one update earlier (PL-B5). A player
/// in an app without a world or without a climate has nothing taken off for the part it does not have.
pub fn player_ground(
	terrain: Option<Res<Terrain>>,
	climate: Option<Res<ClimateManager>>,
	mut players: Query<(&Position, &mut Surroundings, &LocalPlayer)>,
) {
	let wetness = climate.as_ref().map_or(0.0, |climate| climate.puddles().wet_ground());
	for (position, surroundings, _) in players.iter() {
		surroundings.ground_speed_penalty = terrain.as_ref().map_or(0.0, |terrain| {
			let world = terrain.view();
			let ground = ground_at(&*world, (position.x, position.y), position.level, wetness);
			ground_speed_penalty(&ground)
		});
	}
}
