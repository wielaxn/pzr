//! Vision stage: the footsteps the animation announces for a player become sounds the zombies can hear (noise-hearing N1).

use pz_actors::PlayerKind;
use pz_actors::placement::Position;
use pz_animation::FiredEvents;
use pz_core::WorldRng;
use pz_entities::hecs::{Entity, With};
use pz_entities::{In, Query, Res, ResMut, Time};
use pz_stages::{SimStage, WorldSeedNumber};
use pz_world::{SquarePos, Terrain};
use pz_zombies::NoiseQueue;

use crate::logic::player_steps::{step_carry, step_sound};

/// The name of the animation event a footstep is announced as.
const FOOTSTEP_EVENT: &str = "Footstep";
/// Keeps the step draws apart from the other streams of the Vision stage.
const STEP_STREAM_TAG: u64 = 0x5354_4550;

/// Posts a sound for each footstep of a player that is announced. Each draw comes from a stream named by the player, the tick and the event's place in
/// the tick's list.
// pzr:ext D1523 the player's footsteps are the only noise a debug game makes for its zombies (no shout, shot or object makes one yet); the original's world has every maker of noise (noise-hearing N10)
pub fn announce_player_steps(
	fired: In<FiredEvents>,
	terrain: Res<Terrain>,
	time: Res<Time>,
	seed: Res<WorldSeedNumber>,
	mut noise: ResMut<NoiseQueue>,
	mut players: Query<With<(Entity, &Position), &PlayerKind>>,
) {
	if fired.0.is_empty() {
		return;
	}
	let world = terrain.view();
	let stream_seed = seed.phase_seed(time.ticks(), SimStage::Vision) ^ STEP_STREAM_TAG;
	let view = players.view();
	for (index, event) in fired.0.iter().enumerate() {
		if event.name != FOOTSTEP_EVENT {
			continue;
		}
		let Some((_, position)) = view.get(event.actor) else {
			continue;
		};
		let Some((radius, chance)) = step_carry(&event.parameter) else {
			continue;
		};
		let mut rng = WorldRng::for_stream(stream_seed, event.actor.to_bits().get() ^ index as u64);
		if !rng.chance(chance) {
			continue;
		}
		let (x, y, level) = position.square();
		let in_room = world.room_at(SquarePos::new(x, y, level)).is_some();
		noise.post(step_sound((x, y, level), radius, in_room));
	}
}
