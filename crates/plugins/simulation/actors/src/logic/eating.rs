//! What a bite of food does to the one who eats it (spec: sim/eating.md E2 to E6, E8, E9): the statistics move by the bite's amounts, the
//! nutrition counters grow, tobacco and rotten food add their own parts. The bite itself (the share, the readings) is the food's
//! (`pz_items::food::Food::take_bite`).

use pz_items::food::{Bite, RottenDose};

use crate::ecs::components::nutrition::Nutrition;
use crate::logic::extra_stats::{ExtraStat, ExtraStats};
use crate::logic::stats::{BodyStats, Stat};

/// E3: the calorie counter stops here.
const MOST_CALORIES: f32 = 3700.0;
/// E3: the protein counter stops here.
const MOST_PROTEINS: f32 = 1000.0;
/// E9: tobacco lowers hunger by this much whatever the share.
const TOBACCO_HUNGER: f32 = -0.03;
/// E9: a smoker's stress and unhappiness fall by this much per share of tobacco.
const SMOKER_RELIEF_PER_SHARE: f32 = 0.1;

/// E3: the counters grow by these amounts; calories and proteins stop at their limits.
pub fn add_nutrition(
	held: &mut Nutrition,
	calories: f32,
	carbohydrates: f32,
	lipids: f32,
	proteins: f32,
) {
	held.calories = at_most(held.calories + calories, MOST_CALORIES);
	held.carbohydrates += carbohydrates;
	held.lipids += lipids;
	held.proteins = at_most(held.proteins + proteins, MOST_PROTEINS);
}

/// The value held to a limit; a value that is not a number stays one.
fn at_most(
	value: f32,
	limit: f32,
) -> f32 {
	if value > limit {
		limit
	} else {
		value
	}
}

/// The body parts a bite changes.
pub struct Eater<'a> {
	pub stats: &'a mut BodyStats,
	pub extra: &'a mut ExtraStats,
	pub nutrition: &'a mut Nutrition,
	pub is_smoker: bool,
}

impl Eater<'_> {
	/// Applies the bite. `dose` is the draw for a rotten food and is read only when the bite is of one.
	pub fn eat(
		&mut self,
		bite: &Bite,
		dose: RottenDose,
	) {
		let sickness_before = self.extra.get(ExtraStat::FoodSickness);
		self.move_statistics(bite);
		self.add_poison(bite, dose);
		self.add_nutrition(bite);
		if bite.is_tobacco {
			self.smoke(bite, sickness_before);
		}
	}

	/// E2, E4 and E6: the readings times the share, each statistic held in its range.
	fn move_statistics(
		&mut self,
		bite: &Bite,
	) {
		for (stat, amount) in [
			(Stat::Hunger, bite.hunger),
			(Stat::Thirst, bite.thirst),
			(Stat::Stress, bite.stress),
			(Stat::Boredom, bite.boredom),
			(Stat::Unhappiness, bite.unhappiness),
			(Stat::Endurance, bite.endurance),
			(Stat::Fatigue, bite.fatigue),
		] {
			self.stats.add(stat, f64::from(amount));
		}
		self.add_extra(ExtraStat::FoodSickness, bite.food_sickness);
	}

	/// E5 and E8: the poison of the food and the pain that goes with it, and the dose of rotten food.
	fn add_poison(
		&mut self,
		bite: &Bite,
		dose: RottenDose,
	) {
		self.add_extra(ExtraStat::Poison, bite.total_poison(dose));
		self.add_extra(ExtraStat::Pain, bite.pain);
	}

	/// E3: the counters grow; calories and proteins stop at their limits.
	fn add_nutrition(
		&mut self,
		bite: &Bite,
	) {
		add_nutrition(
			self.nutrition,
			bite.calories,
			bite.carbohydrates,
			bite.lipids,
			bite.proteins,
		);
	}

	/// E9: tobacco lowers hunger a little whatever the share; a smoker gets no food sickness and relief from stress and unhappiness.
	fn smoke(
		&mut self,
		bite: &Bite,
		sickness_before: f32,
	) {
		self.stats.add(Stat::Hunger, f64::from(TOBACCO_HUNGER));
		if !self.is_smoker {
			return;
		}
		self.extra.set(ExtraStat::FoodSickness, f64::from(sickness_before));
		let relief = f64::from(SMOKER_RELIEF_PER_SHARE * bite.share);
		self.stats.add(Stat::Stress, -relief);
		self.stats.add(Stat::Unhappiness, -relief);
	}

	fn add_extra(
		&mut self,
		stat: ExtraStat,
		amount: f32,
	) {
		let sum = self.extra.get(stat) + amount;
		self.extra.set(stat, f64::from(sum));
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn bite() -> Bite {
		Bite {
			share: 0.5,
			hunger: -0.08,
			thirst: -0.035,
			stress: 0.0,
			endurance: 0.0,
			boredom: 0.0,
			unhappiness: 0.0,
			fatigue: 0.0,
			calories: 26.0,
			carbohydrates: 7.0,
			lipids: 0.1,
			proteins: 0.15,
			poison: 0.0,
			pain: 0.0,
			food_sickness: 0.0,
			rotten: None,
			is_tobacco: false,
			cooked: false,
			base_hunger: 0.16,
		}
	}

	fn eat(
		bite: &Bite,
		smoker: bool,
		dose: RottenDose,
	) -> (BodyStats, ExtraStats, Nutrition) {
		let (mut stats, mut extra, mut nutrition) =
			(BodyStats::new(), ExtraStats::new(), Nutrition::default());
		stats.set(Stat::Hunger, 0.6);
		Eater {
			stats: &mut stats,
			extra: &mut extra,
			nutrition: &mut nutrition,
			is_smoker: smoker,
		}
		.eat(bite, dose);
		(stats, extra, nutrition)
	}

	#[test]
	fn a_bite_lowers_hunger_and_feeds_the_counters() {
		let (stats, _, nutrition) = eat(&bite(), false, RottenDose::Light);
		assert!((stats.get(Stat::Hunger) - 0.52).abs() < 1e-6);
		assert_eq!(nutrition.calories, 826.0);
		assert_eq!(nutrition.carbohydrates, 7.0);
	}

	#[test]
	fn the_calorie_counter_stops_at_its_limit() {
		let mut big = bite();
		big.calories = 5000.0;
		assert_eq!(eat(&big, false, RottenDose::Light).2.calories, 3700.0);
	}

	#[test]
	fn poison_and_pain_rise_and_a_rotten_food_adds_the_dose_drawn() {
		let mut rotten = bite();
		rotten.share = 1.0;
		rotten.poison = 3.0;
		rotten.pain = 0.5;
		rotten.rotten = Some(pz_items::food::RottenPoison {
			light: 3.2,
			heavy: 8.0,
			heavy_chance: 0.5,
		});
		let (_, light, _) = eat(&rotten, false, RottenDose::Light);
		let (_, heavy, _) = eat(&rotten, false, RottenDose::Heavy);
		assert!((light.get(ExtraStat::Poison) - 6.2).abs() < 1e-5);
		assert!((heavy.get(ExtraStat::Poison) - 11.0).abs() < 1e-5);
		assert_eq!(light.get(ExtraStat::Pain), 0.5);
	}

	#[test]
	fn tobacco_lowers_hunger_and_a_smoker_keeps_off_the_sickness() {
		let mut cigar = bite();
		cigar.hunger = 0.0;
		cigar.is_tobacco = true;
		cigar.food_sickness = 14.0;
		let (plain, plain_extra, _) = eat(&cigar, false, RottenDose::Light);
		let (smoker, smoker_extra, _) = eat(&cigar, true, RottenDose::Light);
		assert!((plain.get(Stat::Hunger) - 0.57).abs() < 1e-6);
		assert_eq!(plain_extra.get(ExtraStat::FoodSickness), 14.0);
		assert_eq!(smoker_extra.get(ExtraStat::FoodSickness), 0.0);
		assert_eq!(smoker.get(Stat::Stress), 0.0);
	}
}
