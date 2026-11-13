//! The nutrition values of a food: calories, carbohydrates, lipids and proteins. The script gives them for the whole food; a creation
//! function may scale them (spec: sim/item-oncreate.md OC17, the fish).

use super::{Food, FoodScript};

/// The four nutrition values of a food.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nutrition {
	pub calories: f32,
	pub carbohydrates: f32,
	pub lipids: f32,
	pub proteins: f32,
}

impl Nutrition {
	/// The values a script gives a new food.
	pub(super) fn of_script(script: &FoodScript) -> Nutrition {
		Nutrition {
			calories: script.calories,
			carbohydrates: script.carbohydrates,
			lipids: script.lipids,
			proteins: script.proteins,
		}
	}
}

impl Food {
	/// `getCalories`.
	pub fn calories(&self) -> f32 {
		self.nutrition.calories
	}

	/// `setCalories`.
	pub fn set_calories(
		&mut self,
		calories: f32,
	) {
		self.nutrition.calories = calories;
	}

	/// `getCarbohydrates`.
	pub fn carbohydrates(&self) -> f32 {
		self.nutrition.carbohydrates
	}

	/// `setCarbohydrates`.
	pub fn set_carbohydrates(
		&mut self,
		carbohydrates: f32,
	) {
		self.nutrition.carbohydrates = carbohydrates;
	}

	/// `getLipids`.
	pub fn lipids(&self) -> f32 {
		self.nutrition.lipids
	}

	/// `setLipids`.
	pub fn set_lipids(
		&mut self,
		lipids: f32,
	) {
		self.nutrition.lipids = lipids;
	}

	/// `getProteins`.
	pub fn proteins(&self) -> f32 {
		self.nutrition.proteins
	}

	/// `setProteins`.
	pub fn set_proteins(
		&mut self,
		proteins: f32,
	) {
		self.nutrition.proteins = proteins;
	}

	/// `getBaseHunger`: the hunger of the whole food when it was made; eating leaves it alone.
	pub fn base_hunger(&self) -> f32 {
		self.base_hunger
	}

	/// `setBaseHunger`.
	pub fn set_base_hunger(
		&mut self,
		hunger: f32,
	) {
		self.base_hunger = hunger;
	}
}

#[cfg(test)]
mod tests {
	use super::super::{Food, FoodScript};

	#[test]
	fn a_new_food_starts_with_the_script_nutrition_and_its_hunger_as_base_hunger() {
		let food = Food::new(FoodScript::sample_apple());
		assert_eq!((food.calories(), food.proteins()), (52.0, 0.3));
		assert_eq!(food.base_hunger(), -0.16);
	}

	#[test]
	fn a_set_nutrition_value_replaces_the_script_value_and_leaves_the_others() {
		let mut food = Food::new(FoodScript::sample_apple());
		food.set_lipids(2.5);
		assert_eq!((food.lipids(), food.carbohydrates()), (2.5, 14.0));
	}
}
