//! Zombies stage (fight): a zombie whose state is over goes on to the next one, and a zombie near its target starts to fight
//! (client-rates Z3 to Z5).

use pz_actors::placement::Position;
use pz_entities::{In, Query, Res, Time};

use crate::ecs::fight_clock::fight_clock;
use crate::ecs::handoffs::Players;
use crate::logic::fight::cycle::{TargetView, next_state};
use crate::logic::fight::state::{Downed, Fight, FightState};
use crate::logic::fight::tunables::FightTunables;
use crate::logic::mind::{Mind, Phase};
use crate::logic::stats::ZombieStats;
use crate::logic::step::PlayerPoint;

/// Moves every zombie through the cycle of the fight. A free zombie lunges when its target is within reach and the way is clear (it
/// walks straight at it, or stands beside it); a zombie that is crossing something or walking round a corner does not.
pub fn advance_fights(
	players: In<Players>,
	tunables: Res<FightTunables>,
	time: Res<Time>,
	mut downed: Query<&Downed>,
	mut zombies: Query<(&Position, &ZombieStats, &Mind, &mut Fight)>,
) {
	let clock = fight_clock(&time);
	let downed = downed.view();
	for (position, stats, mind, fight) in zombies.iter() {
		if fight.0 == FightState::Dead {
			continue;
		}
		let may_start = fight.0 != FightState::Free || clear_way_to_target(mind);
		let target = mind
			.target()
			.filter(|_| may_start)
			.and_then(|handle| players.0.iter().find(|player| player.handle == handle))
			.filter(|player| player.position.level == position.level)
			.map(|player| target_view(position, player, downed.get(player.handle).is_some()));
		fight.0 = next_state(fight.0, stats.kind, target, clock, &tunables);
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

fn target_view(
	position: &Position,
	player: &PlayerPoint,
	down: bool,
) -> TargetView {
	TargetView {
		distance: position.flat_distance_to(player.position),
		down,
	}
}
