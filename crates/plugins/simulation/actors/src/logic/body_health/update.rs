//! One update of the body's health (spec injury-medicine D1 to D16, H1 to H3, M1 to M3; player-danger DG11).
//!
//! The order is: the Bleeding and Injured moodles from the state the last update left; health added by food; each part's own update
//! (its wound loss, regeneration or the cost of the wounds elsewhere, its share of the bleeding, its wound times, its infection and its
//! bandage); the losses the moodle levels cause; overall health. The Pain statistic follows after the movement rules have read the pain
//! (`pain_statistic::update_pain`).

use pz_core::WorldRng;

use crate::logic::body_health::bandage_life::use_up_bandage_life;
use crate::logic::body_health::body_state::BodyHealth;
use crate::logic::body_health::general_losses::{
	DamageCause, DamageEvent, LossInputs, general_losses,
};
use crate::logic::body_health::injury_moodles::refresh_injury_moodles;
use crate::logic::body_health::part_loss::steady_loss;
use crate::logic::body_health::regeneration::{Needs, WoundsElsewhere, regeneration_step};
use crate::logic::body_health::wound_infection::{
	InfectionSources, infect_on_onset, onset_chance, update_wound_infection,
};
use crate::logic::body_health::wound_times::decay_wound_times;
use crate::logic::body_parts::{BODY_PART_COUNT, BodyPart, FULL_PART_HEALTH, Injuries, PartInjury};
use crate::logic::extra_stats::{ExtraStat, ExtraStats};
use crate::logic::moodles::{MoodleType, Moodles};

/// DG11 (6): health given per update and unit of the multiplier while the Food Eaten timer runs.
const FOOD_EATEN_HEALTH: f64 = 0.015;
/// D16: the reduce-infection power is used up this fast per update and unit of the multiplier.
const REDUCE_INFECTION_POWER_USED_UP: f32 = 1.2e-3;
const PERCENT: f64 = 100.0;

/// What the world says about the character in this update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UpdateInputs {
	pub multiplier: f64,
	pub asleep: bool,
	/// The chance of a Heavy Load loss came up and the character is awake, standing and on foot (DG11 (7)).
	pub heavy_load_hit: bool,
	pub poison: f32,
	/// Food sickness, or a wound infection that counts, exceeds the zombie infection (DG11 (7)).
	pub illness_is_worse_than_infection: bool,
}

/// What every part's update reads, the same for all of them.
struct PartContext {
	multiplier: f64,
	step: f64,
	elsewhere: WoundsElsewhere,
	/// The points of overall health bleeding takes from the parts that do not wear a bandage (D6).
	bleeding_points: f64,
	sources: InfectionSources,
}

/// D6: the part's share of what bleeding takes off the body: an equal share of the points, as a share of its own health.
fn bleeding_share(
	part: BodyPart,
	points: f64,
) -> f64 {
	points / BODY_PART_COUNT as f64 * PERCENT / f64::from(part.share())
}

fn health_after_update(
	part: BodyPart,
	injury: &PartInjury,
	context: &PartContext,
) -> f32 {
	let health = f64::from(injury.health);
	let shared = if injury.bandaged {
		0.0
	} else {
		bleeding_share(part, context.bleeding_points)
	};
	let steady = steady_loss(part, injury, context.multiplier);
	let next = if !injury.is_wounded() {
		let gain = context.elsewhere.untouched_part_gain(context.step);
		(health + gain).min(f64::from(FULL_PART_HEALTH)) - shared
	} else if injury.bandaged {
		health - steady
	} else if injury.loses_health_to_wounds() {
		health
			- steady
			- shared
			- context.elsewhere.wounded_part_cost(context.step, !injury.wound_was_seen)
	} else {
		health
	};
	next.max(0.0) as f32
}

fn update_part(
	part: BodyPart,
	injury: &mut PartInjury,
	context: &PartContext,
	draw: &mut dyn FnMut() -> f64,
) {
	injury.health = health_after_update(part, injury, context);
	injury.wound_was_seen = injury.is_wounded();
	decay_wound_times(injury, context.multiplier);
	update_wound_infection(injury, context.multiplier, context.sources);
	if onset_chance(injury) > 0.0 {
		infect_on_onset(injury, draw(), context.multiplier);
	}
	use_up_bandage_life(injury, context.multiplier);
}

/// DG11 (7): food sickness, or the general wound infection when the sandbox factor is above 0, exceeds the zombie infection.
pub fn illness_is_worse_than_infection(
	extra: &ExtraStats,
	injuries: &Injuries,
	wound_infection_factor: f32,
) -> bool {
	let infection = extra.get(ExtraStat::ZombieInfection);
	let wound_infection = injuries.general_wound_infection();
	extra.get(ExtraStat::FoodSickness) > infection
		|| (wound_infection_factor > 0.0 && wound_infection > infection)
}

fn needs_of(moodles: &Moodles) -> Needs {
	Needs {
		hungry: moodles.level(MoodleType::Hungry),
		thirst: moodles.level(MoodleType::Thirst),
		sick: moodles.level(MoodleType::Sick),
	}
}

fn give_food_health(
	injuries: &mut Injuries,
	body: &mut BodyHealth,
	multiplier: f64,
) {
	if body.food_eaten_timer <= 0.0 {
		return;
	}
	injuries.add_general_health(FOOD_EATEN_HEALTH * multiplier);
	body.food_eaten_timer = (f64::from(body.food_eaten_timer) - multiplier).max(0.0) as f32;
}

fn remember_for_next_update(
	injuries: &Injuries,
	body: &mut BodyHealth,
	multiplier: f64,
) {
	body.wounded_parts =
		BodyPart::ALL.iter().filter(|&&part| injuries.part(part).loses_health_to_wounds()).count()
			as u32;
	body.bleeder_existed = BodyPart::ALL.iter().any(|&part| injuries.part(part).bleeds());
	if body.reduce_infection_power > 0.0 {
		let used = REDUCE_INFECTION_POWER_USED_UP * multiplier as f32;
		body.reduce_infection_power = (body.reduce_infection_power - used).max(0.0);
	}
}

/// DG11 (7): the losses the moodle levels cause, taken off the whole body, one event per cause.
fn take_general_losses(
	injuries: &mut Injuries,
	body: &BodyHealth,
	moodles: &Moodles,
	inputs: &UpdateInputs,
) -> Vec<DamageEvent> {
	let needs = needs_of(moodles);
	let losses = general_losses(&LossInputs {
		multiplier: inputs.multiplier,
		bleeding_level: moodles.level(MoodleType::Bleeding),
		hungry: needs.hungry,
		thirst: needs.thirst,
		sick: needs.sick,
		heavy_load: moodles.level(MoodleType::HeavyLoad),
		heavy_load_hit: inputs.heavy_load_hit,
		poison: inputs.poison,
		illness_is_worse_than_infection: inputs.illness_is_worse_than_infection,
		overall_health: body.overall,
	});
	injuries.reduce_general_health(losses.iter().map(|loss| loss.points).sum());
	losses
}

/// DG11: what the bleeding parts took (already taken part by part) counts under the cause `BLEEDING`.
fn record_bleeding(
	events: &mut Vec<DamageEvent>,
	points: f64,
) {
	if points <= 0.0 {
		return;
	}
	match events.iter_mut().find(|event| event.cause == DamageCause::Bleeding) {
		Some(event) => event.points += points,
		None => events.push(DamageEvent {
			cause: DamageCause::Bleeding,
			points,
		}),
	}
}

/// One update of the body's health. `draw` gives the next number from 0 to 1 for the draws of the update (a wound's infection setting in).
/// Returns what was lost, by cause.
pub fn update_body_health(
	injuries: &mut Injuries,
	body: &mut BodyHealth,
	moodles: &mut Moodles,
	inputs: &UpdateInputs,
	draw: &mut dyn FnMut() -> f64,
) -> Vec<DamageEvent> {
	refresh_injury_moodles(injuries, body.overall, body.food_eaten_timer, moodles);
	give_food_health(injuries, body, inputs.multiplier);
	let pool_points = injuries.bleeding_points(inputs.multiplier);
	let context = PartContext {
		multiplier: inputs.multiplier,
		step: regeneration_step(inputs.multiplier, needs_of(moodles), inputs.asleep),
		elsewhere: WoundsElsewhere {
			multiplier: inputs.multiplier,
			wounded_parts: body.wounded_parts,
			bleeder_existed: body.bleeder_existed,
		},
		bleeding_points: pool_points,
		sources: InfectionSources {
			power_active: body.reduce_infection_power > 0.0,
		},
	};
	for part in BodyPart::ALL {
		update_part(part, injuries.part_mut(part), &context, draw);
	}
	let mut events = take_general_losses(injuries, body, moodles, inputs);
	record_bleeding(&mut events, pool_points);
	remember_for_next_update(injuries, body, inputs.multiplier);
	body.updates += 1;
	body.overall = injuries.overall_health();
	events
}

/// DG11 (7): the chance, per thirtieth of a second, that a Heavy Load loss comes up.
const HEAVY_LOAD_CHANCE_PER_THIRTIETH: f64 = 0.1;

// pzr:dev D1703 the 1-in-10 chance per thirtieth of a second of a Heavy Load loss is held as the chance of at least one such event in an update of `multiplier` thirtieths; the original's frame-rate adjustment is source only
/// The chance that a Heavy Load loss comes up in an update of `multiplier` thirtieths of a second.
fn heavy_load_chance(multiplier: f64) -> f64 {
	1.0 - (1.0 - HEAVY_LOAD_CHANCE_PER_THIRTIETH).powf(multiplier)
}

/// One update of the body's health with the conditions of an awake character, the draws taken from `rng`.
pub fn update_body_once(
	injuries: &mut Injuries,
	body: &mut BodyHealth,
	moodles: &mut Moodles,
	extra: &ExtraStats,
	multiplier: f64,
	wound_infection_factor: f32,
	rng: &mut WorldRng,
) -> Vec<DamageEvent> {
	let inputs = UpdateInputs {
		multiplier,
		asleep: false,
		heavy_load_hit: rng.chance(heavy_load_chance(multiplier)),
		poison: extra.get(ExtraStat::Poison),
		illness_is_worse_than_infection: illness_is_worse_than_infection(
			extra,
			injuries,
			wound_infection_factor,
		),
	};
	update_body_health(injuries, body, moodles, &inputs, &mut || rng.unit_f64())
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A health of 50 is held in 32 bits: one step of its last place.
	const F32_STEP_AT_50: f64 = 4.0e-6;

	fn quiet_inputs() -> UpdateInputs {
		UpdateInputs {
			multiplier: 1.0,
			asleep: false,
			heavy_load_hit: false,
			poison: 0.0,
			illness_is_worse_than_infection: false,
		}
	}

	/// One update of a body whose `part` is at 50, with the moodle at the level, and the change of that part's health.
	fn change_of(
		part: BodyPart,
		moodle: MoodleType,
		level: u8,
	) -> f64 {
		let mut injuries = Injuries::new();
		injuries.part_mut(part).health = 50.0;
		let mut body = BodyHealth::default();
		let mut moodles = Moodles::new();
		moodles.set_level(moodle, level);
		update_body_health(&mut injuries, &mut body, &mut moodles, &quiet_inputs(), &mut || 1.0);
		f64::from(injuries.part(part).health) - 50.0
	}

	// ledger: sim.danger.moodle.loss.001, sim.injury.regen.001
	// spec DG11b: Hungry 4 takes -0.000194 from a hand, -0.000055 from the upper torso, -0.000028 from the neck; Thirst 4 -0.00097, -0.00028,
	// -0.00014; the upper arm's -0.000065 and -0.000324 (injury-medicine H2) still hold.
	#[test]
	fn level_four_hunger_and_thirst_take_a_share_by_the_parts_weight() {
		for (part, hungry, thirsty) in [
			// the part, its Hungry 4 change, its Thirst 4 change
			(BodyPart::HandLeft, -0.000194_f64, -0.00097_f64),
			(BodyPart::TorsoUpper, -0.000055, -0.00028),
			(BodyPart::Neck, -0.000028, -0.00014),
			(BodyPart::UpperArmLeft, -0.000065, -0.000324),
		] {
			let close = |expected: f64, actual: f64| (actual - expected).abs() <= F32_STEP_AT_50;
			assert!(close(hungry, change_of(part, MoodleType::Hungry, 4)), "{part:?} hungry");
			assert!(close(thirsty, change_of(part, MoodleType::Thirst, 4)), "{part:?} thirst");
		}
	}

	// spec D12, H1: a healthy body regains nothing it does not need; a hurt part regains 0.002 per update.
	#[test]
	fn a_hurt_untouched_part_regains_the_standard_step() {
		let gained = change_of(BodyPart::UpperArmLeft, MoodleType::Hungry, 0);
		assert!((gained - 0.002).abs() < F32_STEP_AT_50, "{gained}");
	}

	// spec M2, M3: the moodles are set from the state the update finds.
	#[test]
	fn the_update_sets_the_injury_moodles() {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::HandLeft).bleeding = true;
		let mut body = BodyHealth {
			overall: 70.0,
			..BodyHealth::default()
		};
		let mut moodles = Moodles::new();
		update_body_health(&mut injuries, &mut body, &mut moodles, &quiet_inputs(), &mut || 1.0);
		assert_eq!(moodles.level(MoodleType::Bleeding), 1);
		assert_eq!(moodles.level(MoodleType::Injured), 1);
	}

	// spec DG11 (6): while the Food Eaten timer runs it gives health to a hurt part and falls by the multiplier.
	#[test]
	fn the_food_eaten_timer_gives_health_and_runs_down() {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::HandLeft).health = 50.0;
		let mut body = BodyHealth {
			food_eaten_timer: 10.0,
			..BodyHealth::default()
		};
		let mut moodles = Moodles::new();
		update_body_health(&mut injuries, &mut body, &mut moodles, &quiet_inputs(), &mut || 1.0);
		assert!(
			(f64::from(injuries.part(BodyPart::HandLeft).health) - (50.0 + 0.015 + 0.002)).abs()
				< 1e-5
		);
		assert_eq!(body.food_eaten_timer, 9.0);
	}
}
