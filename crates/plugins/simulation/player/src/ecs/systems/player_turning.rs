//! Movement stage: the facing jumps to the direction of the keys, or to the aim while aiming, at once; the body angle follows it (PL-T1 to
//! PL-T3, PL-T5, PL-T6; client-rates T1).

use pz_actors::LocalPlayer;
use pz_actors::placement::Facing;
use pz_entities::hecs::Entity;
use pz_entities::{In, Query, Res, Time};

use crate::ecs::components::{BodyTurn, ClipTurn, Locomotion};
use crate::ecs::handoffs::{Aims, MoveIntents};
use crate::ecs::resources::player_speed_source::PlayerSpeedSource;
use crate::logic::turning::resting_facing;

type TurnParts<'a> = (
	Entity,
	&'a mut BodyTurn,
	&'a mut Facing,
	&'a Locomotion,
	Option<&'a ClipTurn>,
	&'a LocalPlayer,
);

pub fn player_turning(
	intents: In<MoveIntents>,
	aims: In<Aims>,
	time: Res<Time>,
	source: Res<PlayerSpeedSource>,
	mut players: Query<TurnParts<'_>>,
) {
	for (entity, body, facing, locomotion, clip_turn, _) in players.iter() {
		let direction = intents
			.0
			.iter()
			.find(|(asked, _)| *asked == entity)
			.and_then(|(_, intent)| intent.direction);
		match (aims.of(entity), direction) {
			// PL-T1, PL-T5: an aiming player faces the aim, continuous, whatever the keys say; with the mouse on the player the facing stays
			(Some(aim), _) => {
				if let Some(angle) = aim.facing {
					*facing = Facing(angle);
				}
			}
			(None, Some((east, south))) => *facing = Facing::along(east, south),
			(None, None) => {
				if let Some(resting) = resting_facing(facing.0) {
					*facing = Facing(resting);
				}
			}
		}
		let clip_turn =
			clip_turn.and_then(|clip| clip.0).filter(|_| *source == PlayerSpeedSource::ClipTravel);
		body.0.turn_towards_with_clips(facing.0, locomotion.gait, time.delta(), clip_turn);
	}
}
