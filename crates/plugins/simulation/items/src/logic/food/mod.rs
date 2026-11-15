//! Food items: freshness, values by state, weight that follows what is left, and aging by the clock (spec:
//! sim/items-containers.md "Food", rules F1 to F5; ledger sim.items.food.*).

mod aging;
mod bite;
mod nutrition;
mod script;
mod state;
mod uses;
mod values;
mod weight;
mod wild;

pub use aging::{
	AgingSettings, DEFAULT_ELECTRICITY_SHUT_DAYS, DEFAULT_FRIDGE_FACTOR_OPTION,
	DEFAULT_ROT_SPEED_OPTION, LAST_AGED_UNSET, WorldAgeHours, clock_reading_at_age,
	fridge_factor_for_option, rot_speed_for_option, world_age_in_hours,
};
pub use bite::{Bite, RottenDose, RottenPoison};
pub use nutrition::Nutrition;
pub use script::FoodScript;
pub use weight::CustomWeight;
pub use wild::WildFoodPoison;

/// One food item: its script values, the current values of the stats it changes, its age and how it was cooked.
#[derive(Debug, Clone, PartialEq)]
pub struct Food {
	pub(crate) script: FoodScript,
	pub(crate) hunger: f32,
	pub(crate) thirst: f32,
	pub(crate) stress: f32,
	pub(crate) endurance: f32,
	pub(crate) boredom: f32,
	pub(crate) unhappiness: f32,
	/// Age in days.
	pub(crate) age: f32,
	pub(crate) cooked: bool,
	pub(crate) burnt: bool,
	/// Whether the food is frozen solid.
	pub(crate) frozen: bool,
	/// A new item's heat is 1.0 (F2).
	pub(crate) heat: f32,
	/// The world age (hours) at which the food was last aged; unset ([`LAST_AGED_UNSET`]) until the first aging call, which only sets it (CO12).
	pub(crate) last_aged: f32,
	/// `getBaseHunger`: the whole food's hunger at creation; eating does not change it (eating.md E1).
	pub(crate) base_hunger: f32,
	/// The calories, carbohydrates, lipids and proteins of the whole food.
	pub(crate) nutrition: Nutrition,
	/// W9: the weight a script or a creation function set by hand and whether the food reports it.
	pub(crate) custom_weight: CustomWeight,
	/// `getPoisonPower`: the script's value; a creation function may set it.
	pub(crate) poison_power: f32,
}

/// F2: a new food's heat.
const NEW_FOOD_HEAT: f32 = 1.0;

impl Food {
	/// A new food: age 0, raw, with the script's values, never aged.
	pub fn new(script: FoodScript) -> Food {
		Food {
			hunger: script.hunger,
			thirst: script.thirst,
			stress: script.stress,
			endurance: script.endurance,
			boredom: script.boredom,
			unhappiness: script.unhappiness,
			age: 0.0,
			cooked: false,
			burnt: false,
			frozen: false,
			heat: NEW_FOOD_HEAT,
			last_aged: LAST_AGED_UNSET,
			base_hunger: script.hunger,
			nutrition: Nutrition::of_script(&script),
			custom_weight: CustomWeight::off(script.weight),
			poison_power: script.poison_power,
			script,
		}
	}

	/// `getAge`: the age in days.
	pub fn age(&self) -> f32 {
		self.age
	}

	/// `setAge`.
	pub fn set_age(
		&mut self,
		days: f32,
	) {
		self.age = days;
	}

	/// `isCooked`.
	pub fn is_cooked(&self) -> bool {
		self.cooked
	}

	/// `setCooked`.
	pub fn set_cooked(
		&mut self,
		cooked: bool,
	) {
		self.cooked = cooked;
	}

	/// `isBurnt`.
	pub fn is_burnt(&self) -> bool {
		self.burnt
	}

	/// `setBurnt`.
	pub fn set_burnt(
		&mut self,
		burnt: bool,
	) {
		self.burnt = burnt;
	}

	/// `getHungChange`: the stored hunger value, before the state rules of F2.
	pub fn stored_hunger(&self) -> f32 {
		self.hunger
	}

	/// `setHungChange`.
	pub fn set_stored_hunger(
		&mut self,
		hunger: f32,
	) {
		self.hunger = hunger;
	}

	/// `setHeat`.
	pub fn set_heat(
		&mut self,
		heat: f32,
	) {
		self.heat = heat;
	}

	/// `setFrozen`.
	pub fn set_frozen(
		&mut self,
		frozen: bool,
	) {
		self.frozen = frozen;
	}

	/// `getPoisonPower`.
	pub fn poison_power(&self) -> f32 {
		self.poison_power
	}

	/// `setPoisonPower`.
	pub fn set_poison_power(
		&mut self,
		power: f32,
	) {
		self.poison_power = power;
	}

	/// `getFoodSicknessChange`: the script's value as written.
	pub fn food_sickness_change(&self) -> f32 {
		self.script.food_sickness
	}

	/// `getFluReduction`.
	pub fn flu_reduction(&self) -> i32 {
		self.script.flu_reduction
	}

	/// `getPainReduction`.
	pub fn pain_reduction(&self) -> i32 {
		self.script.pain_reduction
	}
}
