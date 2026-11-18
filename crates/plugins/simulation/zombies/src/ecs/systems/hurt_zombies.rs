//! Zombies stage (fight): the weapon hits the clients reported take health from the zombies and put them in the stagger-back, falling
//! or dead state (combat-hit H1 to H7).

use pz_actors::combat::hit_on_zombie::{
	ZombieHit, health_after, hit_zombie, pick_hit_part, zombie_faces_attacker,
};
use pz_actors::placement::{Facing, Position};
use pz_entities::{In, Query, Res, ResMut, Time};
use pz_stages::{SimStage, WorldSeedNumber};

use crate::ecs::fight_clock::fight_clock;
use crate::ecs::handoffs::ReportedHits;
use crate::ecs::resources::fight_reports::{FightEvent, FightEvents, HitReport};
use crate::logic::fight::cycle::FightClock;
use crate::logic::fight::motion::away_from;
use crate::logic::fight::state::{Fight, FightState, LastHit, ZombieBody};
use crate::logic::fight::streams::{FightDraw, fight_stream};
use crate::logic::fight::tunables::FightTunables;

/// Applies each reported hit to its zombie. A hit on a dead zombie, on one that is not there or from an attacker that is not there
/// changes nothing.
pub fn hurt_zombies(
	hits: In<ReportedHits>,
	tunables: Res<FightTunables>,
	time: Res<Time>,
	seed: Res<WorldSeedNumber>,
	mut events: ResMut<FightEvents>,
	mut places: Query<&Position>,
	mut zombies: Query<(&Position, &Facing, &mut ZombieBody, &mut Fight)>,
) {
	let clock = fight_clock(&time);
	let phase_seed = seed.phase_seed(time.ticks(), SimStage::Zombies);
	let places = places.view();
	let mut zombies = zombies.view();
	for (order, report) in hits.0.iter().enumerate() {
		let Some((position, facing, body, fight)) = zombies.get_mut(report.zombie) else {
			continue;
		};
		let Some(attacker) = places.get(report.attacker) else {
			continue;
		};
		if fight.0 == FightState::Dead {
			continue;
		}
		let direction = (attacker.y - position.y).atan2(attacker.x - position.x).to_degrees();
		let faces_attacker = zombie_faces_attacker(facing.0.to_degrees(), direction);
		let result = hit_zombie(&ZombieHit {
			weapon: report.weapon,
			weapon_level: report.weapon_level,
			strength_level: report.strength_level,
			damage_number: report.damage_number,
			delta: report.delta,
			held_in_both_hands: report.held_in_both_hands,
			zombie_faces_attacker: faces_attacker,
			recent_hits: body.recent_hits,
			remote: report.remote,
			ignore_damage: report.ignore_damage,
		});
		body.health = health_after(body.health, result.health_loss);
		body.recent_hits += u32::from(result.adds_recent_hit);
		let mut rng = fight_stream(
			phase_seed,
			FightDraw::HitPart,
			report.zombie.to_bits().get(),
			order as u64,
		);
		let part = pick_hit_part(rng.unit_f64());
		let alive_and_standing = body.health > 0.0 && !fight.0.is_down();
		if alive_and_standing && !report.remote && !report.ignore_damage {
			let mut flag = fight_stream(
				phase_seed,
				FightDraw::CrawlerFlag,
				report.zombie.to_bits().get(),
				order as u64,
			);
			body.crawler_flag |= flag.below(tunables.crawler_flag_one_in) == 0;
		}
		body.last_hit = Some(LastHit {
			hit_force: result.hit_force,
			stagger_time_mod: result.stagger_time_mod,
			part,
			attacker_in_front: faces_attacker,
		});
		events.push(FightEvent::ZombieHit {
			zombie: report.zombie,
			attacker: report.attacker,
			part,
			damage_number: report.damage_number,
		});
		let away = away_from(*position, *attacker);
		let lying_draw = fight_stream(
			phase_seed,
			FightDraw::LyingTime,
			report.zombie.to_bits().get(),
			order as u64,
		)
		.unit_f64();
		fight.0 = state_after_hit(
			fight.0,
			report,
			(body.health, result.staggers_back),
			(clock, away, lying_draw),
			&tunables,
		);
		if fight.0 == FightState::Dead {
			events.push(FightEvent::ZombieDied {
				zombie: report.zombie,
				killer: report.attacker,
			});
		}
	}
}

// pzr:dev D1505 a hit only flags the zombie as a future crawler (one in 30) and the flag changes nothing; it never knocks off a worn item, costs no fall damage, does not make the attacker its target and a stomp on the floor is not told from a hit (zombie-catalogue ZC7, ZC12, ZC13, ZC15)
/// A zombie that dies is dead; one the client knocked down falls; one that is not down staggers back when the hit is not a remote one.
fn state_after_hit(
	state: FightState,
	report: &HitReport,
	(health, staggers_back): (f32, bool),
	(clock, away, lying_draw): (FightClock, (f64, f64), f64),
	tunables: &FightTunables,
) -> FightState {
	if health <= 0.0 {
		FightState::Dead
	} else if report.knocks_down && !state.is_down() {
		FightState::Falling {
			until: clock.after(tunables.knockdown.fall_s),
			lies_for_s: tunables.knockdown.lying_for(lying_draw),
		}
	// pzr:dev D040 a stagger lasts 0.68 s whatever the weapon and the attacker; five lengths were measured and no rule fits them
	} else if staggers_back && !state.is_down() {
		FightState::StaggeredBack {
			until: clock.after(tunables.stagger.duration_s),
			away,
		}
	} else {
		state
	}
}
