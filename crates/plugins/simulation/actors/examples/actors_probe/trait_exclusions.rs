//! Probe `trait-exclusions`: the traits each trait excludes once the exclusion rule of `pz_actors::trait_exclusions`
//! has run over the trait definitions that `pz-data-characters` read. It writes one row per trait for the `pz-content` probe
//! `scripts`, which prints them in the trait lines of harness `data_scripts` (`pz_probe_kit::rule_values`).

use pz_actors::trait_exclusions::close_exclusions;
use pz_content::load_world;
use pz_data::script::script_sources;
use pz_probe_kit::rule_values::{TRAIT_EXCLUSIONS_FILE, write_rows};

use crate::probe_options;

pub fn run(args: &[String]) -> Result<(), String> {
	let options = probe_options::parse(args, TRAIT_EXCLUSIONS_FILE, &[])?;
	let loaded =
		load_world(&script_sources(&options.install, &options.mods)).map_err(|e| e.to_string())?;
	let mut traits = loaded.characters.traits.clone();
	close_exclusions(&mut traits);
	let rows: Vec<(String, Vec<String>)> = traits
		.into_iter()
		.map(|definition| (definition.type_id, definition.mutually_exclusive))
		.collect();
	write_rows(&options.output, &rows)?;
	eprintln!(
		"probe trait-exclusions: {} traits written to {}",
		rows.len(),
		options.output.display()
	);
	Ok(())
}
