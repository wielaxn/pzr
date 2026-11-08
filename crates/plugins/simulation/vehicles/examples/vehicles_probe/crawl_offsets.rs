//! Probe `crawl-offsets`: the crawl offsets that `pz_vehicles::crawl` gives each finished vehicle that `pz-data-vehicles`
//! read. It writes one row per vehicle, named by its full name, for the `pz-content` probe `scripts`, which prints
//! them in the vehicle lines of harness `data_scripts` (`pz_probe_kit::rule_values`). Each offset is written as
//! its shortest text, as the dump shows it.

use pz_content::load_world;
use pz_data::script::script_sources;
use pz_probe_kit::rule_values::{CRAWL_OFFSETS_FILE, write_rows};
use pz_vehicles::crawl::crawl_offsets;

use crate::probe_options;

pub fn run(args: &[String]) -> Result<(), String> {
	let options = probe_options::parse(args, CRAWL_OFFSETS_FILE, &[])?;
	let loaded =
		load_world(&script_sources(&options.install, &options.mods)).map_err(|e| e.to_string())?;
	let rows: Vec<(String, Vec<String>)> = loaded
		.vehicles
		.vehicles
		.iter()
		.map(|vehicle| {
			let offsets = crawl_offsets(vehicle).iter().map(f32::to_string).collect();
			(vehicle.identity.full_name(), offsets)
		})
		.collect();
	write_rows(&options.output, &rows)?;
	eprintln!(
		"probe crawl-offsets: {} vehicles written to {}",
		rows.len(),
		options.output.display()
	);
	Ok(())
}
