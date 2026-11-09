//! The sandbox variables as the numbers the plugins ask for: one adapter for the questions the zombie population and the climate clock
//! put to "where option values come from".

use pz_climate::StartOptions;
use pz_options::SandboxVariables;
use pz_zombies::logic::population::OptionLookup;

/// A game's sandbox variables, read by name. A name the variables do not have, or a value that is no number (a boolean, a list), answers
/// nothing, and the reader keeps the stock's value.
#[derive(Debug, Clone, Copy)]
pub struct SandboxLookup<'a> {
	variables: &'a SandboxVariables,
}

impl<'a> SandboxLookup<'a> {
	pub fn new(variables: &'a SandboxVariables) -> SandboxLookup<'a> {
		SandboxLookup {
			variables,
		}
	}

	/// The sandbox option `ZombieVoronoiNoise`: whether the seeded noise mask thins the stored zombie intensity (the stock: on).
	pub fn voronoi_noise(&self) -> bool {
		self.variables.value("ZombieVoronoiNoise").is_none_or(|text| text == "true")
	}
}

impl OptionLookup for SandboxLookup<'_> {
	fn number(
		&self,
		name: &str,
	) -> Option<f64> {
		self.variables.value(name)?.parse().ok()
	}
}

impl StartOptions for SandboxLookup<'_> {
	fn sandbox_whole(
		&self,
		name: &str,
	) -> Option<i64> {
		self.variables.value(name)?.parse().ok()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn variables(pairs: &[(&str, &str)]) -> SandboxVariables {
		let mut variables = SandboxVariables::defaults();
		for (name, text) in pairs {
			variables.set(name, text).expect("a value the stock accepts");
		}
		variables
	}

	#[test]
	fn numbers_and_wholes_come_from_the_variables() {
		let variables =
			variables(&[("ZombieConfig.PopulationMultiplier", "1.5"), ("DayLength", "7")]);
		let lookup = SandboxLookup::new(&variables);
		assert_eq!(lookup.number("ZombieConfig.PopulationMultiplier"), Some(1.5));
		assert_eq!(lookup.sandbox_whole("DayLength"), Some(7));
		assert_eq!(lookup.number("NoSuchOption"), None);
	}

	#[test]
	fn the_stock_variables_give_the_stock_population_and_the_stock_clock() {
		use pz_climate::{DEFAULT_DAY_LENGTH_MINUTES, WorldClock, world_age_in_hours};
		use pz_zombies::ZombieLore;
		use pz_zombies::logic::population::PopulationOptions;
		let stock = variables(&[]);
		let lookup = SandboxLookup::new(&stock);
		assert_eq!(PopulationOptions::from_lookup(&lookup), PopulationOptions::default());
		assert_eq!(ZombieLore::from_lookup(&lookup), ZombieLore::STOCK);
		let clock = WorldClock::at_age(world_age_in_hours(0, 9.0), DEFAULT_DAY_LENGTH_MINUTES);
		assert_eq!(WorldClock::for_new_world(&lookup), clock.unwrap());
	}

	#[test]
	fn changed_variables_reach_the_population_the_lore_and_the_clock() {
		use pz_climate::WorldClock;
		use pz_zombies::logic::population::PopulationOptions;
		use pz_zombies::{SpeedOption, ZombieLore};
		let changed = variables(&[
			("ZombieConfig.PopulationMultiplier", "2"),
			("Zombies", "6"),
			("ZombieLore.Speed", "1"),
			("StartMonth", "12"),
			("StartDay", "25"),
		]);
		let lookup = SandboxLookup::new(&changed);
		let population = PopulationOptions::from_lookup(&lookup);
		assert_eq!(population.population_multiplier, 2.0);
		assert!(population.zombies_are_off());
		assert_eq!(ZombieLore::from_lookup(&lookup).speed, SpeedOption::Sprinters);
		let date = WorldClock::for_new_world(&lookup).date();
		assert_eq!((date.month, date.day), (11, 24));
	}

	#[test]
	fn a_boolean_is_no_number_and_the_noise_option_reads_as_a_flag() {
		let on = variables(&[]);
		assert_eq!(SandboxLookup::new(&on).number("ZombieVoronoiNoise"), None);
		assert!(SandboxLookup::new(&on).voronoi_noise());
		let off = variables(&[("ZombieVoronoiNoise", "false")]);
		assert!(!SandboxLookup::new(&off).voronoi_noise());
	}
}
