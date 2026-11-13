//! The stock's sandbox variables as the source of the population's options and of a new zombie's `ZombieLore` stats (spec `sim/zombie-population.md`,
//! "Inputs").

use pz_options::SandboxVariables;

use super::options::OptionLookup;

/// The sandbox option that switches the seeded noise mask over the stored zombie intensity (the stock: on).
const VORONOI_NOISE_OPTION: &str = "ZombieVoronoiNoise";

impl OptionLookup for SandboxVariables {
	fn number(
		&self,
		name: &str,
	) -> Option<f64> {
		self.value(name)?.parse().ok()
	}
}

/// Whether the sandbox variables leave the zombie-free noise mask on.
pub fn voronoi_noise_is_on(variables: &SandboxVariables) -> bool {
	variables.value(VORONOI_NOISE_OPTION).is_none_or(|text| text == "true")
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::population::options::PopulationOptions;

	fn variables(pairs: &[(&str, &str)]) -> SandboxVariables {
		let mut variables = SandboxVariables::defaults();
		let pairs: Vec<(String, String)> =
			pairs.iter().map(|(name, text)| ((*name).to_owned(), (*text).to_owned())).collect();
		variables.apply_overrides(&pairs).expect("known options");
		variables
	}

	#[test]
	fn the_zombies_option_of_the_variables_reaches_the_population_options() {
		let none = PopulationOptions::from_lookup(&variables(&[("Zombies", "6")]));
		assert!(none.zombies_are_off());
		let normal = PopulationOptions::from_lookup(&variables(&[]));
		assert_eq!(normal, PopulationOptions::default());
	}

	#[test]
	fn the_dotted_options_are_read_by_their_full_name() {
		let options = PopulationOptions::from_lookup(&variables(&[
			("ZombieConfig.PopulationMultiplier", "0.25"),
			("Distribution", "2"),
		]));
		assert_eq!(options.population_multiplier, 0.25);
		assert_eq!(options.distribution, super::super::options::Distribution::Uniform);
	}

	#[test]
	fn the_noise_mask_is_on_unless_the_variable_says_no() {
		assert!(voronoi_noise_is_on(&variables(&[])));
		assert!(!voronoi_noise_is_on(&variables(&[("ZombieVoronoiNoise", "false")])));
	}
}
