//! Movement stage: a zombie on the ground, falling or dead no longer pushes the characters that touch it.

use pz_entities::Query;
use pz_player::Separation;
use pz_zombies::{Fight, FightState, ZombieBody};

/// A standing zombie is solid; one that is falling, lying, getting up or dead is not (player-collision PK10: a character lying down or a falling
/// zombie is not solid, so it is stepped over and nobody is held back by it).
pub fn set_zombie_solidity(mut zombies: Query<(&Fight, &ZombieBody, &mut Separation)>) {
	for (fight, body, separation) in zombies.iter() {
		separation.solid =
			!(fight.0.is_down() || fight.0 == FightState::Dead || body.health <= 0.0);
	}
}
