//! Zombies stage (fight): the thumps the clients reported make a noise and ask the world to take health from the door or window
//! (zombie-behaviour B5, doors-windows W2, D7).

use pz_entities::{In, Query, Res, ResMut};
use pz_world::Terrain;
use pz_world::ecs::resources::object_health::{ObjectDamage, ObjectDamageRequests};

use crate::ecs::handoffs::ReportedThumps;
use crate::ecs::resources::fight_reports::{FightEvent, FightEvents, ThumpReport};
use crate::ecs::resources::noise_queue::NoiseQueue;
use crate::logic::fight::thump::{ThumpTarget, kind_thumps, thump_damage, thump_target_of};
use crate::logic::fight::tunables::FightTunables;
use crate::logic::sound::{Sound, SoundSource};
use crate::logic::stats::ZombieStats;

/// Makes the noise of each thump and asks the world for its damage, which the World stage of the next tick takes from the object's
/// health (it smashes a window and removes a door when the health is gone) or from the barricade across it. A thump by a zombie that is
/// not there, by a crawler (it never thumps), or on something that cannot be thumped, changes nothing. A lone zombie's thump on a door
/// is a noise and no damage.
pub fn thump_objects(
	thumps: In<ReportedThumps>,
	tunables: Res<FightTunables>,
	terrain: Res<Terrain>,
	mut zombies: Query<&ZombieStats>,
	mut damage: ResMut<ObjectDamageRequests>,
	mut noises: ResMut<NoiseQueue>,
	mut events: ResMut<FightEvents>,
) {
	let zombies = zombies.view();
	for report in &thumps.0 {
		let Some(stats) = zombies.get(report.zombie).filter(|stats| kind_thumps(stats.kind)) else {
			continue;
		};
		let Some(target) = thumped_target(&terrain, report) else {
			continue;
		};
		noises.post(thump_sound(report, &tunables));
		// pzr:dev D042 the world takes a thump's damage and applies the break in the World stage of the next tick; gates are doors with the health of a door, and a barricade is hurt but never breaks the door behind
		let hurt = thump_damage(target, stats.strength, report.thumpers, &tunables.thump);
		if hurt.amount > 0 {
			damage.0.push(ObjectDamage {
				pos: report.square,
				index: report.index,
				amount: hurt.amount,
				target: hurt.target,
			});
			events.push(FightEvent::Thumped {
				square: report.square,
				index: report.index,
				damage: hurt.amount,
			});
		}
	}
}

/// What the thump is on: the object at the place reported, a barricade across it, or a wall piece the client says it is.
fn thumped_target(
	terrain: &Terrain,
	report: &ThumpReport,
) -> Option<ThumpTarget> {
	let view = terrain.view();
	let object = view.square(report.square)?.object(report.index)?;
	let barricaded = view.object_state(object).barricade().is_some();
	thump_target_of(object.kind(), barricaded, report.wall_piece)
}

fn thump_sound(
	report: &ThumpReport,
	tunables: &FightTunables,
) -> Sound {
	let (radius, volume) = tunables.thump.noise;
	Sound {
		x: report.square.x,
		y: report.square.y,
		level: report.square.z,
		radius,
		volume,
		source: SoundSource::Zombie,
	}
}
