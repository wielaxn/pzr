//! The walk, run, walk-injury and idle variables, and the [`Movement`] component that holds them (spec
//! movement-combat V2, V12).

use super::base_speed::{BaseSpeedInputs, base_speed};
use super::constants::{
	IDLE_VARIABLE_BASE, IDLE_VARIABLE_PER_ENDURANCE_LEVEL, RUN_INJURY_DIVISOR,
	RUN_SPEED_PER_SPRINTING_LEVEL, RUN_SPEED_REDUCTION, SPEED_VARIABLE_CEILING,
	WALK_INJURY_SIZE_FOR_FULL_SPEED,
};
use super::gear::GearFactors;
use super::leg_injury::walk_injury;
use super::quirks::MovementQuirks;
use crate::logic::body_parts::Injuries;

/// The four variables an update sets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedVariables {
	/// V2: the walk variable.
	pub walk: f32,
	/// V2: the run variable (the sprint state uses it too).
	pub run: f32,
	/// V6: the walk injury variable.
	pub walk_injury: f32,
	/// V12: the idle variable.
	pub idle: f32,
}

impl Default for SpeedVariables {
	/// A character that has not been updated yet.
	fn default() -> Self {
		SpeedVariables {
			walk: 0.0,
			run: 0.0,
			walk_injury: 0.0,
			idle: IDLE_VARIABLE_BASE,
		}
	}
}

/// What the variables read.
#[derive(Debug, Clone, Copy)]
pub struct SpeedInputs<'a> {
	pub endurance_level: u8,
	pub heavy_load_level: u8,
	pub panic_level: u8,
	pub adrenaline_junkie: bool,
	pub sprinting_level: u8,
	pub gear: GearFactors,
	/// PL-V2: what wet natural ground and sand take off the base speed.
	pub ground_penalty: f32,
	pub injuries: &'a Injuries,
}

impl<'a> SpeedInputs<'a> {
	fn base_inputs(&self) -> BaseSpeedInputs<'a> {
		BaseSpeedInputs {
			endurance_level: self.endurance_level,
			heavy_load_level: self.heavy_load_level,
			panic_level: self.panic_level,
			adrenaline_junkie: self.adrenaline_junkie,
			gear_factor: self.gear.full,
			ground_penalty: self.ground_penalty,
			injuries: self.injuries,
		}
	}
}

/// V2: the walk variable. A wound that slows by more than 0.1 drops the shoe factor (the quirk
/// `barefoot_wounded_walks_faster`).
fn walk_variable(
	base: f32,
	walk_injury: f32,
	gear: &GearFactors,
	quirks: &MovementQuirks,
) -> f32 {
	let keeps_shoe_factor = !quirks.barefoot_wounded_walks_faster
		|| walk_injury.abs() <= WALK_INJURY_SIZE_FOR_FULL_SPEED;
	let walk = if keeps_shoe_factor {
		base * gear.shoe
	} else {
		base
	};
	walk.min(SPEED_VARIABLE_CEILING)
}

/// V2: the run variable.
fn run_variable(
	base: f32,
	walk_injury: f32,
	inputs: &SpeedInputs<'_>,
) -> f32 {
	let run = (base - RUN_SPEED_REDUCTION) * inputs.gear.full
		+ f32::from(inputs.sprinting_level) * RUN_SPEED_PER_SPRINTING_LEVEL
		- walk_injury.abs() / RUN_INJURY_DIVISOR;
	run.min(SPEED_VARIABLE_CEILING)
}

/// V12: the idle variable: 0.01 at full endurance, 0.25 more for each endurance level.
fn idle_variable(endurance_level: u8) -> f32 {
	IDLE_VARIABLE_BASE + IDLE_VARIABLE_PER_ENDURANCE_LEVEL * f32::from(endurance_level)
}

/// V2, V6, V12: the variables for a character's state.
pub fn speed_variables(
	inputs: &SpeedInputs<'_>,
	quirks: &MovementQuirks,
) -> SpeedVariables {
	let base = base_speed(&inputs.base_inputs());
	let injury = walk_injury(inputs.injuries, quirks);
	let mut variables = SpeedVariables {
		walk: walk_variable(base, injury, &inputs.gear, quirks),
		run: run_variable(base, injury, inputs),
		walk_injury: injury,
		idle: idle_variable(inputs.endurance_level),
	};
	if !quirks.speed_variables_can_be_negative {
		variables.walk = variables.walk.max(0.0);
		variables.run = variables.run.max(0.0);
	}
	variables
}

/// A character's movement state: the variables its last update set and the gear factors they used.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Movement {
	pub variables: SpeedVariables,
	pub gear: GearFactors,
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::body_parts::BodyPart;

	const SHOD: GearFactors = GearFactors {
		shoe: 1.0,
		full: 1.0,
	};
	const BAREFOOT: GearFactors = GearFactors {
		shoe: 0.85,
		full: 0.85,
	};

	fn inputs(
		injuries: &Injuries,
		gear: GearFactors,
	) -> SpeedInputs<'_> {
		SpeedInputs {
			endurance_level: 0,
			heavy_load_level: 0,
			panic_level: 0,
			adrenaline_junkie: false,
			sprinting_level: 0,
			gear,
			ground_penalty: 0.0,
			injuries,
		}
	}

	// Spec V2 examples: no shoes, healthy: base 0.74, walk 0.629, run 0.5015; with shoes: 0.8, 0.8, 0.65.
	#[test]
	fn the_specs_healthy_examples_with_and_without_shoes() {
		let injuries = Injuries::new();
		let quirks = MovementQuirks::default();
		let shod = speed_variables(&inputs(&injuries, SHOD), &quirks);
		assert!((shod.walk - 0.8).abs() < 1e-6 && (shod.run - 0.65).abs() < 1e-6);
		let barefoot = speed_variables(&inputs(&injuries, BAREFOOT), &quirks);
		assert!((barefoot.walk - 0.629).abs() < 1e-6 && (barefoot.run - 0.5015).abs() < 1e-5);
	}

	#[test]
	fn sprinting_level_ten_lifts_the_run_variable_by_half() {
		let injuries = Injuries::new();
		let sprinter = SpeedInputs {
			sprinting_level: 10,
			..inputs(&injuries, SHOD)
		};
		let variables = speed_variables(&sprinter, &MovementQuirks::default());
		assert_eq!(variables.run, 1.0);
	}

	#[test]
	fn the_idle_variable_follows_the_endurance_level() {
		let injuries = Injuries::new();
		let idle: Vec<f32> = (0..=4)
			.map(|endurance_level| {
				let tired = SpeedInputs {
					endurance_level,
					..inputs(&injuries, SHOD)
				};
				speed_variables(&tired, &MovementQuirks::default()).idle
			})
			.collect();
		for (value, expected) in idle.iter().zip([0.01, 0.26, 0.51, 0.76, 1.01]) {
			assert!((value - expected).abs() < 1e-6);
		}
	}

	// The kept quirk (V2): a barefoot character with a wounded leg walks faster than an unwounded one.
	#[test]
	fn a_barefoot_wounded_character_walks_faster_unless_the_quirk_is_off() {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::UpperLegLeft).fracture_time = 5.0;
		let faithful = speed_variables(&inputs(&injuries, BAREFOOT), &MovementQuirks::default());
		let healthy =
			speed_variables(&inputs(&Injuries::new(), BAREFOOT), &MovementQuirks::default());
		assert!(faithful.walk > healthy.walk);
		let plain = MovementQuirks {
			barefoot_wounded_walks_faster: false,
			..MovementQuirks::default()
		};
		let fixed = speed_variables(&inputs(&injuries, BAREFOOT), &plain);
		assert!((fixed.walk - 0.629).abs() < 1e-5);
	}

	// Spec V2: the variables have no lower limit: endurance level 3 with heavy load level 4 reads -0.25 (walk, shoes).
	#[test]
	fn the_variables_can_be_negative_unless_the_quirk_is_off() {
		let injuries = Injuries::new();
		let overloaded = SpeedInputs {
			endurance_level: 3,
			heavy_load_level: 4,
			..inputs(&injuries, SHOD)
		};
		let faithful = speed_variables(&overloaded, &MovementQuirks::default());
		assert!((faithful.walk - -0.25).abs() < 1e-6);
		let clamped = MovementQuirks {
			speed_variables_can_be_negative: false,
			..MovementQuirks::default()
		};
		assert_eq!(speed_variables(&overloaded, &clamped).walk, 0.0);
	}
}
