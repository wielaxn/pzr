//! Zombies stage (fight): the bite of an attack lands, or is stopped, at the update a measured time after the attack started (ZC3, ZC4;
//! "Oracle runs" of ZC-RUN-1).

use pz_actors::placement::{Facing, Position};
use pz_entities::hecs::Entity;
use pz_entities::{Out, Query, Res, ResMut, Time};
use pz_stages::{SimStage, WorldSeedNumber};
use pz_world::Terrain;

use crate::ecs::fight_clock::fight_clock;
use crate::ecs::handoffs::LandedBites;
use crate::ecs::resources::fight_reports::{FightEvent, FightEvents};
use crate::logic::fight::attack_outcome::AttackOutcome;
use crate::logic::fight::bite::{BiteCase, BiteVerdict, Side, judge_bite, side_of_zombie};
use crate::logic::fight::state::{Fight, FightState};
use crate::logic::fight::streams::{FightDraw, fight_stream};
use crate::logic::fight::tunables::FightTunables;
use crate::logic::mind::Mind;
use crate::logic::shoving::Shoving;
use crate::logic::sight::line_is_clear;
use crate::logic::stats::ZombieStats;

/// The sides of a roll of 0 to 99.
const ROLL_SIDES: u64 = 100;

/// Judges the bite of each zombie whose attack began exactly the bite delay ago and records what came of it: an event, and the outcome the
/// animation plays. A landed bite is handed on to `wound_landed_victims`.
pub fn land_bites(
	tunables: Res<FightTunables>,
	time: Res<Time>,
	seed: Res<WorldSeedNumber>,
	terrain: Res<Terrain>,
	mut events: ResMut<FightEvents>,
	mut landed: Out<LandedBites>,
	mut victims: Query<(&Position, Option<&Facing>, Option<&Shoving>)>,
	mut zombies: Query<(Entity, &Position, &ZombieStats, &Mind, &Fight, &mut AttackOutcome)>,
) {
	let clock = fight_clock(&time);
	let phase_seed = seed.phase_seed(time.ticks(), SimStage::Zombies);
	let world = terrain.view();
	let victims = victims.view();
	for (zombie, position, stats, mind, fight, outcome) in zombies.iter() {
		let FightState::Attacking {
			since,
			..
		} = fight.0
		else {
			continue;
		};
		if clock.now != clock.after_tick(since, tunables.bite.delay_s) {
			continue;
		}
		let Some(victim) = mind.target() else {
			continue;
		};
		let Some((place, facing, shoving)) = victims.get(victim) else {
			continue;
		};
		let side = facing.map_or(Side::Front, |facing| {
			side_of_zombie(*place, *facing, *position, &tunables.bite)
		});
		let mut rng = fight_stream(phase_seed, FightDraw::BiteSide, zombie.to_bits().get(), 0);
		let case = BiteCase {
			kind: stats.kind,
			distance: position.flat_distance_to(*place),
			line_clear: line_is_clear(&*world, *position, *place),
			victim_shoving: shoving.is_some(),
			side,
			side_roll: rng.below(ROLL_SIDES),
		};
		let verdict = judge_bite(&case, &tunables.bite);
		*outcome = match verdict {
			BiteVerdict::Lands => AttackOutcome::Landed,
			stopped => AttackOutcome::Stopped(stopped),
		};
		if verdict == BiteVerdict::Lands {
			landed.0.push((zombie, victim));
		}
		events.push(match verdict {
			BiteVerdict::Lands => FightEvent::BiteLanded {
				zombie,
				victim,
			},
			why => FightEvent::BiteStopped {
				zombie,
				victim,
				why,
			},
		});
	}
}
