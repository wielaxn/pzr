//! The configuration printout: the levels in force after the arguments are applied (spec LG10).

use super::levels::CompatLevels;
use crate::role::Role;
use crate::stock_category::StockCategory;
use crate::stock_level::{PRINTOUT_ORDER, StockLevel};

/// The heading line.
const HEADING: &str = "Logs configuration:";
/// Width the category names are right-aligned to.
const NAME_WIDTH: usize = 12;

/// The lines to write at General: the heading, one `<name right-aligned>: <Level>` line for every category that is not Off, grouped by
/// level in the order Trace to Error and in table order inside a group, then `Default: <Level>` (Warning on a server, Off in a client).
pub fn configuration_printout(levels: &CompatLevels) -> Vec<String> {
	let mut lines = vec![HEADING.to_owned()];
	for level in PRINTOUT_ORDER {
		for category in StockCategory::all().filter(|c| levels.level(*c) == level) {
			lines.push(format!(
				"{:>NAME_WIDTH$}: {}",
				category.name(),
				level.name()
			));
		}
	}
	lines.push(format!("Default: {}", default_level(levels.role()).name()));
	lines
}

fn default_level(role: Role) -> StockLevel {
	match role {
		Role::Client => StockLevel::Off,
		Role::Server => StockLevel::Warning,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_client_lists_its_six_and_defaults_to_off() {
		let lines = configuration_printout(&CompatLevels::at_start(Role::Client, false));
		assert_eq!(lines[0], "Logs configuration:");
		assert_eq!(lines[1], "     General: General");
		assert_eq!(lines.len(), 1 + 6 + 1);
		assert_eq!(lines.last().unwrap(), "Default: Off");
	}

	#[test]
	fn a_server_lists_warnings_after_general_in_table_order() {
		let lines = configuration_printout(&CompatLevels::at_start(Role::Server, false));
		assert_eq!(lines.len(), 1 + 75 + 1);
		let first_warning = lines.iter().position(|l| l.ends_with(": Warning")).unwrap();
		assert_eq!(lines[first_warning], "      Packet: Warning");
		assert_eq!(lines.last().unwrap(), "Default: Warning");
		assert!(!lines.iter().any(|l| l.contains("DetailedInfo")));
	}

	#[test]
	fn a_long_name_is_not_cut() {
		let lines = configuration_printout(&CompatLevels::at_start(Role::Server, false));
		assert!(lines.contains(&"NetworkFileDebug: Warning".to_owned()));
	}
}
