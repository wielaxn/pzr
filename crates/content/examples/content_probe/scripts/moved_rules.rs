//! The values of rules that live in domain crates, which this probe cannot call: the traits each trait excludes
//! (`pz-actors`) and the crawl offsets of each vehicle (`pz-vehicles`). Their probes run first and write the values
//! (`pz_probe_kit::rule_values`); the trait and vehicle lines print them.

use std::collections::HashMap;
use std::path::Path;

use pz_content::LoadedScripts;
use pz_probe_kit::rule_values::{CRAWL_OFFSETS_FILE, TRAIT_EXCLUSIONS_FILE, read_rows};

pub struct MovedRules {
	exclusions: HashMap<String, Vec<String>>,
	crawl_offsets: HashMap<String, Vec<String>>,
}

impl MovedRules {
	/// Reads both value files; a trait or a vehicle without a row is an error, so a stale file cannot pass.
	pub fn read(root: &Path, loaded: &LoadedScripts) -> Result<MovedRules, String> {
		let rules = MovedRules {
			exclusions: read_rows(&root.join(TRAIT_EXCLUSIONS_FILE))?,
			crawl_offsets: read_rows(&root.join(CRAWL_OFFSETS_FILE))?,
		};
		for definition in &loaded.characters.traits {
			require(
				&rules.exclusions,
				&definition.type_id,
				TRAIT_EXCLUSIONS_FILE,
			)?;
		}
		for vehicle in &loaded.vehicles.vehicles {
			require(
				&rules.crawl_offsets,
				&vehicle.identity.full_name(),
				CRAWL_OFFSETS_FILE,
			)?;
		}
		Ok(rules)
	}

	/// The identifiers of the traits this trait excludes, after the exclusion rule.
	pub fn exclusions_of(&self, type_id: &str) -> &[String] {
		rows_of(&self.exclusions, type_id)
	}

	/// The crawl offsets of the vehicle with this full name, as dump texts.
	pub fn crawl_offsets_of(&self, full_name: &str) -> &[String] {
		rows_of(&self.crawl_offsets, full_name)
	}
}

fn rows_of<'m>(rows: &'m HashMap<String, Vec<String>>, name: &str) -> &'m [String] {
	rows.get(name).map_or(&[], Vec::as_slice)
}

fn require(rows: &HashMap<String, Vec<String>>, name: &str, file: &str) -> Result<(), String> {
	if rows.contains_key(name) {
		Ok(())
	} else {
		Err(format!("{file} has no row for {name}"))
	}
}
