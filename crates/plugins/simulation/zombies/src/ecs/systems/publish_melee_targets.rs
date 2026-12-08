//! Zombies stage (fight): what the swings of others read of each zombie is brought up to date (spec `sim/player-combat.md` PA5, PA8, PA14).

use pz_actors::MeleeTarget;
use pz_actors::combat::hit_list::TargetPosture;
use pz_entities::Query;

use crate::logic::fight::state::{Fight, FightState, ZombieBody};
use crate::logic::mind::Mind;
use crate::logic::stats::{SpeedKind, ZombieStats};

/// What the publication reads of a zombie and writes for the swings.
type Published = (
	&'static Fight,
	&'static ZombieBody,
	&'static ZombieStats,
	Option<&'static Mind>,
	&'static mut MeleeTarget,
);

/// Writes each zombie's posture, count of recent hits, health and whether it has a target into its `MeleeTarget`.
pub fn publish_melee_targets(mut zombies: Query<Published>) {
	for (fight, body, stats, mind, target) in zombies.iter() {
		*target = MeleeTarget {
			posture: posture_of(fight.0, stats.kind),
			recent_hits: body.recent_hits,
			health: body.health,
			has_target: mind.is_some_and(|mind| mind.target().is_some()),
		};
	}
}

/// A dead zombie is gone, one that fell or lies is lying, one that rises is getting up, a crawler crawls, every other stands.
fn posture_of(state: FightState, kind: SpeedKind) -> TargetPosture {
	match state {
		FightState::Dead => TargetPosture::Gone,
		FightState::Falling { .. } | FightState::Lying { .. } => TargetPosture::Lying,
		FightState::GettingUp { .. } => TargetPosture::GettingUp,
		_ if kind == SpeedKind::Crawler => TargetPosture::Crawling,
		_ => TargetPosture::Standing,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_core::Tick;

	#[test]
	fn the_posture_follows_the_fight_state_and_the_kind_of_zombie() {
		let until = Tick(10);
		assert_eq!(
			posture_of(FightState::Dead, SpeedKind::Shambler),
			TargetPosture::Gone
		);
		assert_eq!(
			posture_of(FightState::Lying { until }, SpeedKind::Shambler),
			TargetPosture::Lying
		);
		assert_eq!(
			posture_of(FightState::GettingUp { until }, SpeedKind::Crawler),
			TargetPosture::GettingUp
		);
		assert_eq!(
			posture_of(FightState::Free, SpeedKind::Crawler),
			TargetPosture::Crawling
		);
		assert_eq!(
			posture_of(
				FightState::Lunging {
					since: pz_core::Tick(0)
				},
				SpeedKind::Sprinter
			),
			TargetPosture::Standing
		);
	}
}
