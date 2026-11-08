//! What a free zombie notices and hears, and what it does about it (spec `sim/client-rates.md` S1 to S8, `sim/noise-hearing.md` N3 to N9).

use pz_actors::placement::{Facing, Position};
use pz_core::{Tick, WorldRng};
use pz_entities::hecs::Entity;

use crate::logic::hearing::{spot_to_walk_to, zombie_hears};
use crate::logic::mind::{Goal, Mind, Phase};
use crate::logic::reaction::draw_reaction;
use crate::logic::sight::{NoticeRolls, line_is_clear, zombie_notices};
use crate::logic::stats::ZombieStats;
use crate::logic::step::StepEnv;

/// What a zombie does about the first sound it hears: where it will walk to and when it turns and sets off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeardSound {
	/// East-west square of the spot it walks toward.
	pub x: i32,
	/// North-south square of the spot.
	pub y: i32,
	/// The level of the sound.
	pub level: i32,
	/// When it leaves the idle state and begins the turn.
	pub turn_at: Tick,
	/// When it begins to walk.
	pub walk_at: Tick,
}

/// The first player in the list that the zombie notices.
pub fn noticed_player(
	env: &StepEnv<'_>,
	(position, facing): (Position, Facing),
	stats: &ZombieStats,
) -> Option<Entity> {
	env.players
		.iter()
		.find(|player| {
			zombie_notices(
				&env.tunables.sight,
				env.world,
				position,
				facing,
				stats.sight,
				NoticeRolls {
					inside_cone: stats.notice_roll,
					outside_cone: stats.outside_cone_roll,
				},
				player.position,
			)
		})
		.map(|player| player.handle)
}

/// The zombie heard a sound: it will leave the idle state, turn, and walk toward a spot near it (N6, N8). The draws come from the
/// zombie's own stream, the reaction first and the spot second.
pub fn heard_sound(
	env: &StepEnv<'_>,
	position: Position,
	stats: &ZombieStats,
	rng: &mut WorldRng,
) -> Option<HeardSound> {
	let sound = env.sounds.iter().find(|sound| {
		zombie_hears(&env.tunables.hearing, env.world, sound, position, stats.hearing)
	})?;
	let reaction = draw_reaction(&env.tunables.reaction, rng);
	let line_clear = line_is_clear(env.world, position, sound.place());
	let (x, y) =
		spot_to_walk_to(&env.tunables.hearing, sound, position, stats.hearing, line_clear, rng);
	let turn_at = env.after(reaction.leave_idle_s);
	Some(HeardSound {
		x,
		y,
		level: sound.level,
		turn_at,
		walk_at: Tick(turn_at.0 + env.ticks(reaction.turn_s)),
	})
}

/// The zombie noticed a player: it takes the player as its target and walks.
pub fn take_notice(
	mind: &mut Mind,
	player: Entity,
) {
	mind.goal = Goal::Target(player);
	mind.phase = Phase::Walking;
	mind.route = None;
}

/// The zombie reacts to the sound it heard: it will turn at `turn_at` and walk at `walk_at`.
pub fn take_hearing(
	mind: &mut Mind,
	heard: HeardSound,
) {
	mind.goal = Goal::Spot {
		x: heard.x,
		y: heard.y,
		level: heard.level,
	};
	mind.route = None;
	mind.phase = Phase::Reacting {
		turn_at: heard.turn_at,
		walk_at: heard.walk_at,
		asked: false,
	};
}
