//! Animation stage: each zombie's fight state and movement become the variables its action state machine reads.

use pz_actors::placement::Position;
use pz_animation::AnimationVariables;
use pz_core::Tick;
use pz_entities::{Query, Res, Time};
use pz_zombies::{AttackOutcome, Fight, Mind, ZombieBody, ZombieStats};

use crate::ecs::components::previous_place::PreviousPlace;
use crate::logic::animation_variables::ZombieVariables;
use crate::logic::attack_variables::AttackVariables;
use crate::logic::zombie_motion::ZombieMotion;

/// What the variables are made from, and the variables they are written to.
type Animated = (
	&'static Fight,
	&'static AttackOutcome,
	&'static ZombieBody,
	&'static Mind,
	&'static ZombieStats,
	&'static Position,
	&'static mut PreviousPlace,
	&'static mut AnimationVariables,
);

/// Writes the stagger, fall, lying and death variables of every animated zombie that has a fight state, and its walk. A zombie whose health is gone is
/// dead whatever its state says.
// pzr:dev D1504 a zombie never ragdolls: the variables that allow a ragdoll are not set, so the machine plays the clip-based stagger and fall nodes (render/animation-ragdoll AR2, AR3)
pub fn set_zombie_animation_variables(
	time: Res<Time>,
	mut zombies: Query<Animated>,
) {
	let now = Tick(time.ticks());
	for (fight, outcome, body, mind, stats, position, previous, variables) in zombies.iter() {
		let moved = previous.0 != *position;
		previous.0 = *position;
		ZombieVariables::of(fight.0, body.last_hit, body.health <= 0.0).write_to(variables);
		ZombieMotion::of(mind, fight.0, stats, moved, now).write_to(variables);
		AttackVariables::of(fight.0, *outcome, moved).write_to(variables);
	}
}
