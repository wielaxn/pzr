//! The sandbox options the population reads (spec `sim/zombie-population.md`, "Inputs").

/// Where option values come from. The simulation implements it over its option objects; tests over a list.
pub trait OptionLookup {
	/// A number or choice option by its sandbox name (`ZombieConfig.PopulationMultiplier`), when the source has it.
	fn number(
		&self,
		name: &str,
	) -> Option<f64>;
}

/// `Distribution`: where outdoor zombies live (P1, P4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Distribution {
	/// 1, the stock: only chunks with a stored intensity above zero hold outdoor zombies.
	UrbanFocused,
	/// 2: every chunk can hold zombies, whatever its intensity.
	Uniform,
}

/// The `Zombies` option has levels 1 to 5 that did not move the outdoor count (P3) and 6, none at all.
pub const NO_ZOMBIES_LEVEL: u8 = 6;

/// The options of the population, with the stock server's values as `Default`.
#[derive(Debug, Clone, PartialEq)]
pub struct PopulationOptions {
	/// `Zombies`, 1 to 6 (6 is none).
	pub zombies: u8,
	/// `Distribution`.
	pub distribution: Distribution,
	/// `ZombieConfig.PopulationMultiplier` (0.65).
	pub population_multiplier: f64,
	/// `ZombieConfig.PopulationStartMultiplier` (1).
	pub start_multiplier: f64,
	/// `ZombieConfig.PopulationPeakMultiplier` (1.5).
	pub peak_multiplier: f64,
	/// `ZombieConfig.PopulationPeakDay` (28).
	pub peak_day: f64,
	/// `ZombieConfig.RespawnHours` (0: off).
	pub respawn_hours: f64,
	/// `ZombieConfig.RespawnUnseenHours` (0).
	pub respawn_unseen_hours: f64,
	/// `ZombieConfig.RespawnMultiplier` (0).
	pub respawn_multiplier: f64,
	/// `ZombieConfig.RedistributeHours` (12; 0 is off).
	pub redistribute_hours: f64,
	/// `ZombieLore.Toughness`, 1 to 4 (4, random, is the stock).
	pub toughness: u8,
}

impl Default for PopulationOptions {
	fn default() -> Self {
		PopulationOptions {
			zombies: 4,
			distribution: Distribution::UrbanFocused,
			population_multiplier: 0.65,
			start_multiplier: 1.0,
			peak_multiplier: 1.5,
			peak_day: 28.0,
			respawn_hours: 0.0,
			respawn_unseen_hours: 0.0,
			respawn_multiplier: 0.0,
			redistribute_hours: 12.0,
			toughness: 4,
		}
	}
}

impl PopulationOptions {
	/// Reads the options a source has; the others keep the stock value.
	pub fn from_lookup(source: &dyn OptionLookup) -> PopulationOptions {
		let stock = PopulationOptions::default();
		let number = |name: &str, default: f64| source.number(name).unwrap_or(default);
		PopulationOptions {
			zombies: number("Zombies", f64::from(stock.zombies)) as u8,
			distribution: match number("Distribution", 1.0) as u8 {
				2 => Distribution::Uniform,
				_ => Distribution::UrbanFocused,
			},
			population_multiplier: number(
				"ZombieConfig.PopulationMultiplier",
				stock.population_multiplier,
			),
			start_multiplier: number(
				"ZombieConfig.PopulationStartMultiplier",
				stock.start_multiplier,
			),
			peak_multiplier: number("ZombieConfig.PopulationPeakMultiplier", stock.peak_multiplier),
			peak_day: number("ZombieConfig.PopulationPeakDay", stock.peak_day),
			respawn_hours: number("ZombieConfig.RespawnHours", stock.respawn_hours),
			respawn_unseen_hours: number(
				"ZombieConfig.RespawnUnseenHours",
				stock.respawn_unseen_hours,
			),
			respawn_multiplier: number("ZombieConfig.RespawnMultiplier", stock.respawn_multiplier),
			redistribute_hours: number("ZombieConfig.RedistributeHours", stock.redistribute_hours),
			toughness: number("ZombieLore.Toughness", f64::from(stock.toughness)) as u8,
		}
	}

	/// P3: with `Zombies` 6 nothing is made, outdoors or in rooms.
	pub fn zombies_are_off(&self) -> bool {
		self.zombies == NO_ZOMBIES_LEVEL
	}

	/// P16: redistribution works when its interval is above zero.
	pub fn redistribution_is_on(&self) -> bool {
		self.redistribute_hours > 0.0
	}

	/// P18: respawn works when its interval is above zero and its multiplier is.
	pub fn respawn_is_on(&self) -> bool {
		self.respawn_hours > 0.0 && self.respawn_multiplier > 0.0
	}
}

#[cfg(test)]
mod tests {
	use std::collections::HashMap;

	use super::*;

	struct Listed(HashMap<&'static str, f64>);

	impl OptionLookup for Listed {
		fn number(
			&self,
			name: &str,
		) -> Option<f64> {
			self.0.get(name).copied()
		}
	}

	#[test]
	fn a_source_with_nothing_gives_the_stock_server() {
		assert_eq!(
			PopulationOptions::from_lookup(&Listed(HashMap::new())),
			PopulationOptions::default()
		);
	}

	#[test]
	fn the_listed_options_are_read_by_their_sandbox_names() {
		let source = Listed(HashMap::from([
			("Zombies", 6.0),
			("Distribution", 2.0),
			("ZombieConfig.PopulationStartMultiplier", 2.0),
			("ZombieConfig.RespawnHours", 12.0),
			("ZombieConfig.RespawnMultiplier", 0.3),
			("ZombieConfig.RedistributeHours", 0.0),
		]));
		let options = PopulationOptions::from_lookup(&source);
		assert!(options.zombies_are_off());
		assert_eq!(options.distribution, Distribution::Uniform);
		assert_eq!(options.start_multiplier, 2.0);
		assert!(options.respawn_is_on());
		assert!(!options.redistribution_is_on());
	}
}
