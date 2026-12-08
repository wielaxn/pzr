//! The losses of overall health that the moodle levels cause (spec player-danger DG11 (7), DG11a, DG11b).
//!
//! They are taken from the whole body, an equal share of the points from each part (injury-medicine P4).

use crate::logic::body_health::bleeding::bleeding_moodle_points;

/// Why the body lost health; the text is what `OnPlayerGetDamage` carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageCause {
	Poison,
	Hungry,
	Sick,
	Bleeding,
	Thirst,
	HeavyLoad,
	Infection,
}

impl DamageCause {
	pub fn text(self) -> &'static str {
		match self {
			DamageCause::Poison => "POISON",
			DamageCause::Hungry => "HUNGRY",
			DamageCause::Sick => "SICK",
			DamageCause::Bleeding => "BLEEDING",
			DamageCause::Thirst => "THIRST",
			DamageCause::HeavyLoad => "HEAVYLOAD",
			DamageCause::Infection => "INFECTION",
		}
	}
}

/// Health lost for one cause in one update, in points of overall health.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DamageEvent {
	pub cause: DamageCause,
	pub points: f64,
}

/// DG11 (7): the points a level-4 moodle takes per update and unit of the multiplier.
const TOP_LEVEL: u8 = 4;
const TOP_LEVEL_POINTS: f64 = 0.0165;
/// DG11 (7): Hungry at level 4 takes this share of the top-level points, Thirst this one.
const HUNGRY_SHARE: f64 = 1.0 / 50.0;
const THIRST_SHARE: f64 = 1.0 / 10.0;
/// DG11 (7): poison above this level takes `POISON_POINTS` times the poison over 10, at most 3 times.
const POISON_THRESHOLD: f32 = 10.0;
const POISON_POINTS: f64 = 0.0035;
const POISON_DIVISOR: f64 = 10.0;
const POISON_MOST_STEPS: f64 = 3.0;
/// DG11 (7): Heavy Load at level 3 or 4 takes the top-level points over `(5 - level) / 10`.
const HEAVY_LOAD_LEVELS: [u8; 2] = [3, 4];
const HEAVY_LOAD_LEVEL_BASE: u8 = 5;
const HEAVY_LOAD_DIVISOR: f64 = 10.0;
/// DG11 (7): the loss from Heavy Load applies only while overall health is above this.
const HEAVY_LOAD_HEALTH_FLOOR: f32 = 75.0;

/// What the body's state says about the losses of one update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LossInputs {
	pub multiplier: f64,
	pub bleeding_level: u8,
	pub hungry: u8,
	pub thirst: u8,
	pub sick: u8,
	pub heavy_load: u8,
	/// The chance of a Heavy Load loss came up this update and the character is awake, standing and on foot.
	pub heavy_load_hit: bool,
	pub poison: f32,
	/// The Sick moodle's cause is an illness: food sickness, or a wound infection that counts, exceeds the zombie infection (DG11 (7)).
	pub illness_is_worse_than_infection: bool,
	pub overall_health: f32,
}

fn poison_points(inputs: &LossInputs) -> f64 {
	if inputs.poison <= POISON_THRESHOLD || inputs.sick < 1 {
		return 0.0;
	}
	let steps = (f64::from(inputs.poison) / POISON_DIVISOR).min(POISON_MOST_STEPS);
	POISON_POINTS * inputs.multiplier * steps
}

fn heavy_load_points(inputs: &LossInputs) -> f64 {
	if !inputs.heavy_load_hit
		|| !HEAVY_LOAD_LEVELS.contains(&inputs.heavy_load)
		|| inputs.overall_health <= HEAVY_LOAD_HEALTH_FLOOR
	{
		return 0.0;
	}
	let scale = f64::from(HEAVY_LOAD_LEVEL_BASE - inputs.heavy_load) / HEAVY_LOAD_DIVISOR;
	TOP_LEVEL_POINTS * inputs.multiplier / scale
}

/// DG11 (7), DG11a, DG11b: the losses of this update by cause.
pub fn general_losses(inputs: &LossInputs) -> Vec<DamageEvent> {
	let top_level = TOP_LEVEL_POINTS * inputs.multiplier;
	let candidates = [
		(DamageCause::Poison, poison_points(inputs)),
		(
			DamageCause::Hungry,
			if inputs.hungry == TOP_LEVEL {
				top_level * HUNGRY_SHARE
			} else {
				0.0
			},
		),
		(
			DamageCause::Sick,
			if inputs.sick == TOP_LEVEL && inputs.illness_is_worse_than_infection {
				top_level
			} else {
				0.0
			},
		),
		(
			DamageCause::Bleeding,
			if inputs.bleeding_level == TOP_LEVEL {
				bleeding_moodle_points(inputs.multiplier)
			} else {
				0.0
			},
		),
		(
			DamageCause::Thirst,
			if inputs.thirst == TOP_LEVEL {
				top_level * THIRST_SHARE
			} else {
				0.0
			},
		),
		(DamageCause::HeavyLoad, heavy_load_points(inputs)),
	];
	candidates
		.into_iter()
		.filter(|(_, points)| *points > 0.0)
		.map(|(cause, points)| DamageEvent {
			cause,
			points,
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	fn calm() -> LossInputs {
		LossInputs {
			multiplier: 1.0,
			bleeding_level: 0,
			hungry: 0,
			thirst: 0,
			sick: 0,
			heavy_load: 0,
			heavy_load_hit: false,
			poison: 0.0,
			illness_is_worse_than_infection: false,
			overall_health: 100.0,
		}
	}

	fn points(inputs: &LossInputs) -> f64 {
		general_losses(inputs).iter().map(|event| event.points).sum()
	}

	// ledger: sim.danger.moodle.loss.001
	// spec DG11 (7): Hungry 4 takes 0.00033 m, Thirst 4 0.00165 m, Bleeding 4 0.0165 m, Sick 4 0.0165 m.
	#[test]
	fn level_four_moodles_take_their_points() {
		let hungry = LossInputs {
			hungry: 4,
			multiplier: 4.5,
			..calm()
		};
		assert!((points(&hungry) - 0.00033 * 4.5).abs() < 1e-12);
		let thirsty = LossInputs {
			thirst: 4,
			..calm()
		};
		assert!((points(&thirsty) - 0.00165).abs() < 1e-12);
		let bleeding = LossInputs {
			bleeding_level: 4,
			..calm()
		};
		assert!((points(&bleeding) - 0.0165).abs() < 1e-12);
	}

	// spec DG11 (7): Sick 4 takes health only when an illness exceeds the zombie infection.
	#[test]
	fn sick_costs_only_for_an_illness() {
		let sick = LossInputs {
			sick: 4,
			..calm()
		};
		assert_eq!(points(&sick), 0.0);
		let ill = LossInputs {
			illness_is_worse_than_infection: true,
			..sick
		};
		assert!((points(&ill) - 0.0165).abs() < 1e-12);
	}

	// spec DG11 (7): Heavy Load 3 takes 0.0825 m and 4 takes 0.165 m, only above 75 health and when the chance came up.
	#[test]
	fn heavy_load_takes_its_points_above_75_health() {
		let load3 = LossInputs {
			heavy_load: 3,
			heavy_load_hit: true,
			..calm()
		};
		assert!((points(&load3) - 0.0825).abs() < 1e-12);
		let load4 = LossInputs {
			heavy_load: 4,
			..load3
		};
		assert!((points(&load4) - 0.165).abs() < 1e-12);
		assert_eq!(
			points(&LossInputs {
				overall_health: 75.0,
				..load4
			}),
			0.0
		);
		assert_eq!(
			points(&LossInputs {
				heavy_load_hit: false,
				..load4
			}),
			0.0
		);
	}

	// spec DG11 (7): poison above 10 with a sick moodle takes 0.0035 m per ten, at most three tens.
	#[test]
	fn poison_takes_points_up_to_three_steps() {
		let poisoned = LossInputs {
			poison: 20.0,
			sick: 1,
			..calm()
		};
		assert!((points(&poisoned) - 0.007).abs() < 1e-12);
		assert!(
			(points(&LossInputs {
				poison: 90.0,
				..poisoned
			}) - 0.0105)
				.abs()
				< 1e-12
		);
		assert_eq!(
			points(&LossInputs {
				sick: 0,
				..poisoned
			}),
			0.0
		);
	}
}
