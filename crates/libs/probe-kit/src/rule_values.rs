//! Values that a rule outside the data crates works out and the `pz-content` probe prints in a dump line.
//!
//! Some dump lines of the data harnesses show a value that a gameplay rule computes from what the data crates read (the
//! traits a trait excludes, the crawl offsets of a vehicle). The rule lives in its domain crate, which the
//! `pz-content` probe cannot call, so the domain crate's probe writes the values to a small file and the `pz-content` probe reads it
//! back. A file holds one row per name: the name, then its values, separated by tabs.

use std::collections::HashMap;
use std::path::Path;

use crate::dump::write_lines;

/// The traits each trait excludes after the exclusion rule ran (`pz-actors`, probe `trait-exclusions`).
pub const TRAIT_EXCLUSIONS_FILE: &str = ".local/engine/scripts_trait_exclusions.tsv";
/// The crawl offsets of each vehicle (`pz-vehicles`, probe `crawl-offsets`).
pub const CRAWL_OFFSETS_FILE: &str = ".local/engine/scripts_crawl_offsets.tsv";

const SEPARATOR: char = '\t';

/// Writes one row per name with its values, creating the folder and replacing the file.
pub fn write_rows(path: &Path, rows: &[(String, Vec<String>)]) -> Result<(), String> {
	let lines: Vec<String> = rows
		.iter()
		.map(|(name, values)| encode_row(name, values))
		.collect();
	write_lines(path, lines.iter().map(String::as_str))
}

/// The values of each name in the file written by [`write_rows`].
pub fn read_rows(path: &Path) -> Result<HashMap<String, Vec<String>>, String> {
	let text = std::fs::read_to_string(path).map_err(|e| {
		format!(
			"cannot read {}: {e} (run the probe that writes it first)",
			path.display()
		)
	})?;
	Ok(text.lines().map(decode_row).collect())
}

fn encode_row(name: &str, values: &[String]) -> String {
	let mut cells = vec![name];
	cells.extend(values.iter().map(String::as_str));
	cells.join(&SEPARATOR.to_string())
}

fn decode_row(line: &str) -> (String, Vec<String>) {
	let mut cells = line.split(SEPARATOR).map(str::to_owned);
	let name = cells.next().unwrap_or_default();
	(name, cells.collect())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_row_keeps_its_name_and_values_in_order() {
		let values = vec!["0.5".to_owned(), "1.25".to_owned()];
		let line = encode_row("Base.Van", &values);
		assert_eq!(decode_row(&line), ("Base.Van".to_owned(), values));
	}

	#[test]
	fn a_row_without_values_decodes_to_an_empty_list() {
		assert_eq!(
			decode_row(&encode_row("Base.Van", &[])),
			("Base.Van".to_owned(), Vec::new())
		);
	}
}
