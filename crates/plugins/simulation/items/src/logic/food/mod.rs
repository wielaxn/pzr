//! Food items: freshness, values by state, weight that follows what is left, and aging by the clock (spec:
//! sim/items-containers.md "Food", rules F1 to F5; ledger sim.items.food.*).

mod aging;
mod script;
mod state;
mod values;
mod weight;

pub use aging::{
	AgingSettings, DEFAULT_ELECTRICITY_SHUT_DAYS, DEFAULT_FRIDGE_FACTOR_OPTION,
	DEFAULT_ROT_SPEED_OPTION, WorldAgeHours, clock_reading_at_age, fridge_factor_for_option,
	rot_speed_for_option, world_age_in_hours,
};
pub use script::FoodScript;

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
	/// A new item's heat is 1.0 (F2).
	pub(crate) heat: f32,
	/// The world age (hours) at which the food was last aged; its creation moment at first (F3).
	pub(crate) last_aged: f32,
}

/// F2: a new food's heat.
const NEW_FOOD_HEAT: f32 = 1.0;

impl Food {
	/// A new food made at world age `created_at`: age 0, raw, with the script's values.
	pub fn new(
		script: FoodScript,
		created_at: WorldAgeHours,
	) -> Food {
		Food {
			hunger: script.hunger,
			thirst: script.thirst,
			stress: script.stress,
			endurance: script.endurance,
			boredom: script.boredom,
			unhappiness: script.unhappiness,
			script,
			age: 0.0,
			cooked: false,
			burnt: false,
			heat: NEW_FOOD_HEAT,
			last_aged: created_at.0,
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
}
