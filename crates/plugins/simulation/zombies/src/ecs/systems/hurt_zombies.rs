//! Zombies stage (fight): the weapon hits the clients reported take health from the zombies and put them in the stagger-back, falling
//! or dead state (combat-hit H1 to H7).

use pz_actors::combat::hit_on_zombie::{
	ZombieHit, health_after, hit_zombie, pick_hit_part, zombie_faces_attacker,
};
use pz_actors::HitReport;
use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::combat::shove::{LyingFacing, seen_from};
use pz_actors::placement::{Facing, Position};
use pz_entities::{In, Query, Res, ResMut, Time};
use pz_stages::{SimStage, WorldSeedNumber};

use crate::ecs::fight_clock::fight_clock;
use crate::ecs::handoffs::ReportedHits;
use crate::ecs::resources::fight_reports::{FightEvent, FightEvents};
use crate::logic::fight::cycle::FightClock;
use crate::logic::fight::motion::away_from;
use crate::logic::fight::shove_slide::{HIT_REACHES_ZOMBIE_AFTER_UPDATES, Slide};
use crate::logic::fight::state::{Fight, FightState, LastHit, ZombieBody};
use crate::logic::fight::streams::{FightDraw, fight_stream};
use crate::logic::fight::tunables::{FightTunables, SHOVE_FALL_UPDATES};

/// Applies each reported hit to its zombie and, for a hit of the local player's swing, tells the Lua host what came of it. A hit on a dead zombie, on one that is not there or from an attacker that is not there
/// changes nothing.
pub fn hurt_zombies(
	hits: In<ReportedHits>,
	tunables: Res<FightTunables>,
	time: Res<Time>,
	seed: Res<WorldSeedNumber>,
	mut events: ResMut<FightEvents>,
	mut places: Query<&Position>,
	mut zombies: Query<(&Position, &Facing, &mut ZombieBody, &mut Fight)>,
	mut killers: Query<&mut BodyHealth>,
) {
	let clock = fight_clock(&time);
	let phase_seed = seed.phase_seed(time.ticks(), SimStage::Zombies);
	let places = places.view();
	let mut zombies = zombies.view();
	let mut killers = killers.view();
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
			damage_multiplier: report.damage_multiplier,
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
		let shoved = report.ignore_damage && !report.remote;
		let fall_s = if shoved {
			let looked = seen_from((attacker.x, attacker.y), (position.x, position.y), facing.0);
			body.slide = Some(Slide::of_shove(clock.now, report.knocks_down, looked, facing.0, away));
			shove_fall_seconds(looked, clock.rate.per_second())
		} else {
			body.slide = None;
			tunables.knockdown.fall_s
		};
		fight.0 = state_after_hit(
			fight.0,
			report,
			(body.health, result.staggers_back),
			(clock, away, (fall_s, lying_draw)),
			&tunables,
		);
		if fight.0 == FightState::Dead {
			events.push(FightEvent::ZombieDied {
				zombie: report.zombie,
				killer: report.attacker,
			});
			if let Some(killer) = killers.get_mut(report.attacker) {
				killer.zombie_kills += 1;
			}
		}
	}
}

// pzr:dev D1505 a hit only flags the zombie as a future crawler (one in 30) and the flag changes nothing; it never knocks off a worn item, costs no fall damage, does not make the attacker its target and a stomp on the floor is not told from a hit (zombie-catalogue ZC7, ZC12, ZC13, ZC15)
/// A zombie that dies is dead; one the client knocked down falls; one that is not down staggers back when the hit is not a remote one.
fn state_after_hit(
	state: FightState,
	report: &HitReport,
	(health, staggers_back): (f32, bool),
	(clock, away, (fall_s, lying_draw)): (FightClock, (f64, f64), (f64, f64)),
	tunables: &FightTunables,
) -> FightState {
	if health <= 0.0 {
		FightState::Dead
	} else if report.knocks_down && !state.is_down() {
		FightState::Falling {
			until: clock.after(fall_s),
			lies_for_s: tunables.knockdown.lying_for(lying_draw),
		}
	// pzr:dev D040 a stagger lasts 0.68 s whatever the weapon and the attacker; five lengths were measured and no rule fits them
	} else if staggers_back && !state.is_down() {
		FightState::StaggeredBack {
			until: clock.after(tunables.stagger.duration_s),
			away,
			after_attack: false,
		}
	} else {
		state
	}
}

/// The seconds a zombie knocked down by a shove falls before it lies on the floor, from the update the hit reaches it. The stock's count is from the collision moment
/// and the hit reaches the zombie [`HIT_REACHES_ZOMBIE_AFTER_UPDATES`] later (D1571).
fn shove_fall_seconds(
	looked: LyingFacing,
	_ticks_per_second: u32,
) -> f64 {
	let updates = match looked {
		LyingFacing::Toward => SHOVE_FALL_UPDATES.toward,
		LyingFacing::Away => SHOVE_FALL_UPDATES.away,
		LyingFacing::Across => SHOVE_FALL_UPDATES.across,
	};
	f64::from(updates - HIT_REACHES_ZOMBIE_AFTER_UPDATES) / UPDATES_PER_SECOND
}

/// The updates of the stock's count in one second.
const UPDATES_PER_SECOND: f64 = 60.0;
