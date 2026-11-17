//! The 344 options of the stock's debug registry, in the order the Lua sees them (spec/ui/debug-mode.md DB30): read from the one data table
//! `spec/ui/debug-options.tsv`, which holds the measured names, defaults and debug-only flags. The table is embedded as it is, so it is never typed
//! again in code.

use crate::types::debug_option::DebugOption;

/// The table: a header line and one line for each option with the columns `index`, `name`, `default`, `debug_only` and more.
const STOCK_TABLE: &str = include_str!("../../../../../../spec/ui/debug-options.tsv");

/// How many options the stock's registry holds.
pub const STOCK_OPTION_COUNT: usize = 344;

const NAME_COLUMN: usize = 1;
const DEFAULT_COLUMN: usize = 2;
const DEBUG_ONLY_COLUMN: usize = 3;

fn flag(text: &str) -> bool {
	text == "true"
}

/// The stock's options, each at its default.
pub fn stock_options() -> Vec<DebugOption> {
	STOCK_TABLE
		.lines()
		.skip(1)
		.filter(|line| !line.is_empty())
		.map(|line| {
			let columns: Vec<&str> = line.split('\t').collect();
			let default = flag(columns[DEFAULT_COLUMN]);
			DebugOption {
				name: columns[NAME_COLUMN].to_owned(),
				default,
				debug_only: flag(columns[DEBUG_ONLY_COLUMN]),
				value: default,
			}
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_table_has_the_344_options_263_of_them_debug_only() {
		let options = stock_options();
		assert_eq!(options.len(), STOCK_OPTION_COUNT);
		assert_eq!(options.iter().filter(|option| option.debug_only).count(), 263);
		assert_eq!(options[0].name, "Asset.SlowLoad");
		assert_eq!(options[343].name, "Statistics.DisplayAllDebugStats");
	}
}
