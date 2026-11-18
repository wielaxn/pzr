//! Zombies stage (fight): a zombie whose state is over goes on to the next one, and a zombie near its target starts to fight
//! (client-rates Z3 to Z5).

use pz_actors::placement::Position;
use pz_entities::{In, Query, Res, Time};
use pz_world::Terrain;

use crate::ecs::fight_clock::fight_clock;
use crate::ecs::handoffs::Players;
use crate::logic::fight::attack_outcome::AttackOutcome;
use crate::logic::fight::cycle::{CONTACT_TOLERANCE, TargetView, next_state};
use crate::logic::fight::state::{Downed, Fight, FightState};
use crate::logic::fight::tunables::FightTunables;
use crate::logic::held_down::HeldDown;
use crate::logic::mind::{Mind, Phase};
use crate::logic::no_attack::NoAttack;
use crate::logic::sight::line_is_clear;
use crate::logic::stats::ZombieStats;
use crate::logic::step::PlayerPoint;

/// What the cycle reads and writes of a zombie.
type Fighting = (
	&'static Position,
	&'static ZombieStats,
	&'static Mind,
	&'static mut Fight,
	Option<&'static mut AttackOutcome>,
	Option<&'static NoAttack>,
);

/// Moves every zombie through the cycle of the fight. A free zombie lunges when its target is within reach and the way is clear (it
/// walks straight at it, or stands beside it); a zombie that is crossing something or walking round a corner does not.
pub fn advance_fights(
	players: In<Players>,
	tunables: Res<FightTunables>,
	time: Res<Time>,
	terrain: Res<Terrain>,
	mut downed: Query<&Downed>,
	mut held_down: Query<&HeldDown>,
	mut zombies: Query<Fighting>,
) {
	let clock = fight_clock(&time);
	let downed = downed.view();
	let held_down = held_down.view();
	let world = terrain.view();
	for (position, stats, mind, fight, outcome, no_attack) in zombies.iter() {
		if fight.0 == FightState::Dead {
			continue;
		}
		let may_start = fight.0 != FightState::Free || clear_way_to_target(mind);
		let target = mind
			.target()
			.filter(|_| may_start)
			.and_then(|handle| players.0.iter().find(|player| player.handle == handle))
			.filter(|player| player.position.level == position.level)
			.map(|player| {
				let standing =
					(downed.get(player.handle).is_some(), held_down.get(player.handle).is_some());
				target_view(
					position,
					player,
					standing,
					(&*world, tunables.lunge.contact_distance(stats.kind)),
				)
			});
		let next = next_state(fight.0, stats.kind, target, clock, &tunables);
		if let (
			Some(outcome),
			FightState::Attacking {
				since,
				..
			},
		) = (outcome, next)
			&& since == clock.now
		{
			*outcome = AttackOutcome::Pending;
		}
		fight.0 = if no_attack.is_some() {
			stay_in_contact(next)
		} else {
			next
		};
	}
}

/// A zombie that does not attack stays in the lunge once it touches its target: it neither bites nor eats.
fn stay_in_contact(state: FightState) -> FightState {
	match state {
		FightState::Attacking {
			..
		}
		| FightState::Eating {
			..
		} => FightState::Lunging,
		other => other,
	}
}

/// The zombie walks straight at its target or stands beside it.
// pzr:dev D040 a lunge starts only from a straight walk at the target or from beside it; the original's own test of a clear way is not measured
fn clear_way_to_target(mind: &Mind) -> bool {
	match mind.phase {
		Phase::AtTarget => true,
		Phase::Walking => mind.route.as_ref().is_some_and(|route| route.is_straight_run()),
		_ => false,
	}
}

/// What the cycle reads of the target. Whether a wall or a closed door lies between is only looked at once the zombie is in contact.
// pzr:dev D1532 a wall or a closed door between a zombie and its target is read as a blocked sight line (walls and closed doors, not glass or fences); the original tests the edges between the squares, which no run separated from this
fn target_view(
	position: &Position,
	player: &PlayerPoint,
	(down, held_down): (bool, bool),
	(world, contact): (&dyn pz_world::WorldView, f64),
) -> TargetView {
	let distance = position.flat_distance_to(player.position);
	TargetView {
		distance,
		down,
		held_down,
		blocked: distance <= contact + CONTACT_TOLERANCE
			&& !line_is_clear(world, *position, player.position),
	}
}
