//! Zombies stage (fight): the attacks the clients decided have landed make wounds on the part they asked, unless the clothing stops
//! them (injury-medicine W1 and W6, clothing H1).

use pz_actors::body_parts::Injuries;
use pz_actors::combat::zombie_wound::{
	WoundDraws, make_zombie_wound, roll_wound_kind, wound_gets_through,
};
use pz_entities::{In, Query, Res, ResMut, Time};
use pz_stages::{SimStage, WorldSeedNumber};

use crate::ecs::handoffs::ReportedLandings;
use crate::ecs::resources::fight_reports::{FightEvent, FightEvents};
use crate::logic::fight::state::{Fight, FightState};
use crate::logic::fight::streams::{FightDraw, fight_stream};

/// Rolls the kind of each landed attack, lets the worn defense stop it with its chance, and makes the wound on the part asked. An
/// attack from a dead zombie, or on a character with no injuries, changes nothing.
pub fn wound_victims(
	landings: In<ReportedLandings>,
	time: Res<Time>,
	seed: Res<WorldSeedNumber>,
	mut events: ResMut<FightEvents>,
	mut attackers: Query<&Fight>,
	mut victims: Query<&mut Injuries>,
) {
	let phase_seed = seed.phase_seed(time.ticks(), SimStage::Zombies);
	let attackers = attackers.view();
	let mut victims = victims.view();
	for (order, report) in landings.0.iter().enumerate() {
		let alive = attackers.get(report.zombie).is_some_and(|fight| fight.0 != FightState::Dead);
		let Some(injuries) = victims.get_mut(report.victim).filter(|_| alive) else {
			continue;
		};
		let draw = |which| {
			fight_stream(phase_seed, which, report.zombie.to_bits().get(), order as u64).unit_f64()
		};
		let kind = roll_wound_kind(draw(FightDraw::WoundKind));
		let event =
			if wound_gets_through(report.defense.against(kind), draw(FightDraw::WoundBlocked)) {
				let draws = WoundDraws {
					time: draw(FightDraw::WoundTime) as f32,
					bleeding: draw(FightDraw::WoundBleeding) as f32,
				};
				make_zombie_wound(injuries.part_mut(report.part), report.part, kind, draws);
				FightEvent::WoundMade {
					victim: report.victim,
					part: report.part,
					kind,
				}
			} else {
				FightEvent::WoundStopped {
					victim: report.victim,
					part: report.part,
					kind,
				}
			};
		events.push(event);
	}
}
