//! Probe `colors`: the system colour table and the colour-blind palette in the text form the oracle probe
//! `tests/oracle/entities/probes/colors.lua` prints (harness `data_colors`).

use pz_data_entity_scripts::xui_skins::{
	REPORTED_SYSTEM_COLOR_COUNT, colour_blind_palette, system_colors,
};

use crate::dump::write_lines;
use crate::options;
use pz_probe_kit::ordered::Json;

const DEFAULT_OUTPUT: &str = ".local/engine/data_colors.jsonl";

pub fn run(args: &[String]) -> Result<(), String> {
	let options = options::parse(args, DEFAULT_OUTPUT, &[])?;
	let mut lines = Vec::new();
	for (kind, table) in [("color", system_colors()), ("cb", colour_blind_palette())] {
		for (name, c) in table {
			let text = format!(
				"{kind}\t{name}\t{:.6}\t{:.6}\t{:.6}\t{:.6}",
				c.r, c.g, c.b, c.a
			);
			lines.push(colour_line(&text));
		}
	}
	let counts = format!(
		"count\t{REPORTED_SYSTEM_COLOR_COUNT}\t{}",
		colour_blind_palette().len()
	);
	lines.push(colour_line(&counts));
	write_lines(&options.output, lines.iter().map(String::as_str))?;
	eprintln!(
		"probe colors: {} lines written to {}",
		lines.len(),
		options.output.display()
	);
	Ok(())
}

fn colour_line(text: &str) -> String {
	Json::object([("kind", Json::text("colour")), ("text", Json::text(text))]).line()
}
