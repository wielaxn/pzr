//! The health a landing asks for (spec player-traversal TF3 steps 1 to 5). Where the loss goes (the body parts, the knees, the wounds) is
//! the body's: this is the request.

use pz_core::WorldRng;

use crate::logic::fall::{damage_speed, hard_speed, lethal_speed};

/// TF3 step 1: the base loss is this times the square of the speed over the hard-fall speed.
const BASE_LOSS: f64 = 115.0;
/// TF3 step 1: the base loss is multiplied by a uniform draw between these.
const DRAW_LOW: f64 = 0.5;
const DRAW_HIGH: f64 = 1.0;
/// TF3 step 2: the carried weight over the carrying limit counts up to this.
const MOST_LOAD_FACTOR: f64 = 1.8;
/// TF3 step 3: natural ground (grass, dirt) takes this share.
const NATURAL_GROUND_FACTOR: f64 = 0.8;
/// TF3 step 3: the loss falls by this much for each level of Fitness and of Nimble, down to a tenth.
const SKILL_STEP: f64 = 0.05;
const LEAST_SKILL_FACTOR: f64 = 0.1;
/// TF3 step 4: the chance of a lucky landing is one in this minus the Nimble level; on natural ground a second chance of one in the next.
const LUCKY_ODDS: i32 = 80;
const LUCKY_ODDS_NATURAL: i32 = 65;
/// TF3 step 4: a lethal fall that is not lucky asks for this much (certain death); a lucky one takes this share of the computed loss.
const CERTAIN_DEATH_LOSS: f64 = 1000.0;
const LUCKY_LETHAL_SHARE: f64 = 0.05;

/// What the loss reads of the character and the landing (TF3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandingInputs {
	/// The carried weight over the carrying limit.
	pub load_fraction: f64,
	/// The floor is natural ground (a tile that begins `blends_natural`).
	pub natural_floor: bool,
	pub nimble_level: u8,
	pub fitness_level: u8,
	/// 1.4 for Obese or Emaciated, 1.2 for Overweight or Very Underweight, else 1.
	pub weight_trait_factor: f64,
}

/// TF3 step 3: the factor of the body's weight trait.
pub fn weight_trait_factor(
	obese_or_emaciated: bool,
	overweight_or_very_underweight: bool,
) -> f64 {
	if obese_or_emaciated {
		1.4
	} else if overweight_or_very_underweight {
		1.2
	} else {
		1.0
	}
}

/// TF3 step 4: the landing is lucky, which removes the damage; on natural ground a failed first roll gets a second.
fn lucky_landing(
	inputs: &LandingInputs,
	rng: &mut WorldRng,
) -> bool {
	let nimble = i32::from(inputs.nimble_level);
	let mut lucky = rng.unit_f64() < 1.0 / f64::from(LUCKY_ODDS - nimble);
	if inputs.natural_floor && !lucky {
		lucky = rng.unit_f64() < 1.0 / f64::from(LUCKY_ODDS_NATURAL - nimble);
	}
	lucky
}

/// TF3 steps 1 to 5 without the injured-limb factors: the general health reduction a landing at `speed` asks for, 0 below the damage speed.
/// An empty inventory takes none from any fall short of lethal (the load factor is a multiplier).
pub fn landing_loss_request(
	speed: f64,
	inputs: &LandingInputs,
	rng: &mut WorldRng,
) -> f64 {
	if speed < damage_speed() {
		return 0.0;
	}
	let lethal = speed >= lethal_speed();
	let lucky = lucky_landing(inputs, rng);
	let ratio = speed / hard_speed();
	let draw = DRAW_LOW + (DRAW_HIGH - DRAW_LOW) * rng.unit_f64();
	let mut loss = BASE_LOSS * ratio * ratio * draw * inputs.load_fraction.min(MOST_LOAD_FACTOR);
	if inputs.natural_floor {
		loss *= NATURAL_GROUND_FACTOR;
	}
	loss *= inputs.weight_trait_factor;
	loss *= skill_factor(inputs.fitness_level) * skill_factor(inputs.nimble_level);
	match (lethal, lucky) {
		(true, false) => CERTAIN_DEATH_LOSS,
		(true, true) => loss * LUCKY_LETHAL_SHARE,
		(false, true) => 0.0,
		(false, false) => loss,
	}
}

fn skill_factor(level: u8) -> f64 {
	(1.0 - SKILL_STEP * f64::from(level)).max(LEAST_SKILL_FACTOR)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::fall::speed_after_falling;

	fn plain(load_fraction: f64) -> LandingInputs {
		LandingInputs {
			load_fraction,
			natural_floor: false,
			nimble_level: 0,
			fitness_level: 0,
			weight_trait_factor: 1.0,
		}
	}

	fn mean_loss(
		height: f64,
		inputs: &LandingInputs,
	) -> f64 {
		let mut rng = WorldRng::from_seed(11);
		(0..6000)
			.map(|_| landing_loss_request(speed_after_falling(height), inputs, &mut rng).min(100.0))
			.sum::<f64>()
			/ 6000.0
	}

	#[test]
	fn no_damage_below_the_damage_speed_and_none_for_an_empty_inventory() {
		let mut rng = WorldRng::from_seed(1);
		assert_eq!(landing_loss_request(speed_after_falling(0.49), &plain(2.0), &mut rng), 0.0);
		for _ in 0..200 {
			assert_eq!(landing_loss_request(speed_after_falling(1.0), &plain(0.0), &mut rng), 0.0);
		}
	}

	/// TF3 (measured, pf1_doland): at 1.0 and a load of 0.5625 the mean loss was 30.7, at 0.51 it was 16.6.
	#[test]
	fn the_mean_loss_of_a_half_load_is_the_measured_one() {
		let at_one = mean_loss(1.0, &plain(0.5625));
		assert!((at_one - 30.7).abs() < 0.04 * 30.7 + 1.5, "{at_one}");
		let at_half = mean_loss(0.51, &plain(0.5625));
		assert!((at_half - 16.6).abs() < 0.04 * 16.6 + 1.0, "{at_half}");
	}

	#[test]
	fn natural_ground_and_a_heavy_body_scale_the_loss() {
		let stone = mean_loss(1.0, &plain(0.5625));
		let grass = mean_loss(
			1.0,
			&LandingInputs {
				natural_floor: true,
				..plain(0.5625)
			},
		);
		assert!((grass / stone - 0.8).abs() < 0.08, "{}", grass / stone);
		let obese = mean_loss(
			1.0,
			&LandingInputs {
				weight_trait_factor: weight_trait_factor(true, false),
				..plain(0.5625)
			},
		);
		assert!((obese / stone - 1.4).abs() < 0.1);
	}

	/// TF19 (measured): a fall from 3.51 or more kills an empty-handed character 29 or 30 times in 30.
	#[test]
	fn a_lethal_fall_asks_for_certain_death_unless_lucky() {
		let mut rng = WorldRng::from_seed(5);
		let deaths = (0..3000)
			.filter(|_| {
				landing_loss_request(speed_after_falling(3.6), &plain(0.0), &mut rng) >= 1000.0
			})
			.count();
		assert!(deaths > 2850 && deaths < 2990, "{deaths} of 3000");
	}
}
