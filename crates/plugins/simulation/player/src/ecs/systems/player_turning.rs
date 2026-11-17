//! Movement stage: the facing jumps to the direction of the keys, or to the aim while aiming, at once; the body angle follows it (PL-T1 to
//! PL-T3, PL-T5, PL-T6; client-rates T1).

use pz_actors::LocalPlayer;
use pz_actors::placement::Facing;
use pz_entities::hecs::Entity;
use pz_entities::{In, Query, Res, Time};

use crate::ecs::components::{BodyTurn, ClipTurn, Locomotion};
use crate::ecs::handoffs::{Aims, MoveIntents};
use crate::ecs::resources::player_speed_source::PlayerSpeedSource;

type TurnParts<'a> = (
	Entity,
	&'a mut BodyTurn,
	&'a mut Facing,
	&'a Locomotion,
	Option<&'a ClipTurn>,
	&'a LocalPlayer,
);

/// PL-T7: the character cannot turn while it is knocked down, getting up or lying on the ground.
fn turn_is_locked(locomotion: &Locomotion) -> bool {
	locomotion.lying_down
}

pub fn player_turning(
	intents: In<MoveIntents>,
	aims: In<Aims>,
	time: Res<Time>,
	source: Res<PlayerSpeedSource>,
	mut players: Query<TurnParts<'_>>,
) {
	for (entity, body, facing, locomotion, clip_turn, _) in players.iter() {
		// PL-T7: the knock-down, the get-up and lying on the ground freeze the facing and the body; the turn the keys ask for is played after
		// the state is left.
		if turn_is_locked(locomotion) {
			continue;
		}
		let wanted_angle = intents
			.0
			.iter()
			.find(|(asked, _)| *asked == entity)
			.and_then(|(_, intent)| intent.wanted_angle);
		match (locomotion.vault, aims.of(entity), wanted_angle) {
			// TV4 a: from the second update of a vault the character faces the way it vaults, whatever the keys say
			(Some(vault), _, _) => *facing = Facing(vault.facing_angle()),
			// PL-T1, PL-T5: an aiming player faces the aim, continuous, whatever the keys say; with the mouse on the player the facing stays
			(None, Some(aim), _) => {
				if let Some(angle) = aim.facing {
					*facing = Facing(angle);
				}
			}
			(None, None, Some(angle)) => *facing = Facing(f64::from(angle)),
			// PL-T1: with no key and no aim nothing sets the facing, the body keeps the last direction it was asked to (the stock's body and
			// facing stayed on south for 140 updates after the keys went up: `release_*`, 2026-11-11)
			(None, None, None) => {}
		}
		let clip_turn =
			clip_turn.and_then(|clip| clip.0).filter(|_| *source == PlayerSpeedSource::ClipTravel);
		let standing_aim = aims.of(entity).is_some() && locomotion.gait.is_none();
		if standing_aim {
			body.0.turn_towards_standing_aim(facing.0, time.delta(), clip_turn);
		} else {
			body.0.stop_aim_turn();
			body.0.turn_towards_with_clips(facing.0, locomotion.gait, time.delta(), clip_turn);
		}
	}
}
