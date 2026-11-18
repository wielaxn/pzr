//! Zombies stage (fight): a sprinter's attack slows the one it attacks (ZC5; "Oracle runs" of ZC-RUN-1).

use pz_entities::hecs::{Entity, World as Entities};
use pz_entities::{Resources, Time};

use crate::ecs::step_env::tick_rate_of;
use crate::logic::fight::slow::{AttackSlow, slowed_by_attack};
use crate::logic::fight::state::{Fight, FightState};
use crate::logic::fight::tunables::FightTunables;
use crate::logic::mind::Mind;
use crate::logic::stats::{SpeedKind, ZombieStats};

/// Raises the slow factor and the slow timer of every character a sprinter attacks in this update. The character gets the component when it is
/// first attacked.
// pzr:dev D1535 the slow factor and timer rise as measured but the played character's movement does not read them and nothing lowers them again
pub fn slow_attacked(
	entities: &mut Entities,
	resources: &Resources,
) {
	let (Some(tunables), Some(time)) =
		(resources.read::<FightTunables>(), resources.read::<Time>())
	else {
		return;
	};
	let rate = f64::from(tick_rate_of(&time).per_second());
	let attacked: Vec<(Entity, SpeedKind)> = entities
		.query::<(&Fight, &Mind, &ZombieStats)>()
		.iter()
		.filter(|(fight, _, _)| matches!(fight.0, FightState::Attacking { .. }))
		.filter_map(|(_, mind, stats)| mind.target().map(|victim| (victim, stats.kind)))
		.collect();
	for (victim, kind) in attacked {
		let before = entities.get::<&AttackSlow>(victim).map(|slow| *slow).unwrap_or_default();
		let after = slowed_by_attack(before, kind, rate, &tunables.slow);
		if after != before {
			let _ = entities.insert_one(victim, after);
		}
	}
}
