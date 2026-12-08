//! Movement stage: a zombie on the ground, falling or dead no longer pushes the characters that touch it, and one that attacks or eats holds on
//! to its victim.

use pz_entities::Query;
use pz_player::Separation;
use pz_zombies::{Fight, FightState, ZombieBody};

/// A standing zombie is solid; one that is falling, lying, getting up or dead is not (player-collision PK10: a character lying down or a falling
/// zombie is not solid, so it is stepped over and nobody is held back by it). A zombie in the attack or eating state holds on: nobody pushes
/// it and it pushes nobody that stands still (PK11, PK15; zombie-crowd CR3).
pub fn set_zombie_solidity(mut zombies: Query<(&Fight, &ZombieBody, &mut Separation)>) {
	for (fight, body, separation) in zombies.iter() {
		separation.solid =
			!(fight.0.is_down() || fight.0 == FightState::Dead || body.health <= 0.0);
		separation.holding = is_holding_on(fight.0);
		separation.pushable = !separation.holding;
	}
}

/// PK15: the zombie is attacking or eating.
fn is_holding_on(state: FightState) -> bool {
	matches!(state, FightState::Attacking { .. } | FightState::Eating { .. })
}
