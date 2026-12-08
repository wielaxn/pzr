//! Zombies stage (fight): a dead character lies where it fell, so the zombies eat it as they eat a downed one (spec zombie-behaviour F8,
//! player-danger DG1).

use pz_actors::body_health::body_state::BodyHealth;
use pz_entities::hecs::Entity;
use pz_entities::{Commands, Query};

use crate::logic::fight::state::Downed;

/// Marks every dead character that is not yet marked as downed.
pub fn down_the_dead(
	mut commands: Commands,
	mut bodies: Query<(Entity, &BodyHealth, Option<&Downed>)>,
) {
	for (entity, body, downed) in bodies.iter() {
		if body.death.dead && downed.is_none() {
			commands.insert_one(entity, Downed);
		}
	}
}
