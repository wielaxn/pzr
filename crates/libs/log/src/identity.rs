//! What produced a log: the engine, its revision and the game build it is pinned to (spec LG33, extension D240).

use crate::report_links::ISSUES_LINK;

/// The facts the banner's identity line and the native header carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
	/// The engine's version.
	pub engine_version: String,
	/// The short git revision of the build.
	pub git_revision: String,
	/// True when the tree had changes that were not committed.
	pub dirty: bool,
	/// The pinned game build, `42.22.0 e013dbb529`.
	pub game_build: String,
	/// The stock's own version line, kept byte for byte, `version=42.22.0 e013dbb529 demo=false`.
	pub stock_version_line: String,
}

impl Identity {
	/// The line that follows the stock's version line in the banner of the compat console and DebugLog files.
	// pzr:ext D240 an extra banner line names the engine, its revision and where to report, so a pzr log is not taken for the stock's
	pub fn banner_line(&self) -> String {
		format!(
			"engine=pzr {} rev={}{} game-build={} report={}",
			self.engine_version,
			self.git_revision,
			if self.dirty { " dirty" } else { "" },
			self.game_build,
			ISSUES_LINK
		)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn identity(dirty: bool) -> Identity {
		Identity {
			engine_version: "0.1.0".into(),
			git_revision: "2f0adde".into(),
			dirty,
			game_build: "42.22.0 e013dbb529".into(),
			stock_version_line: "version=42.22.0 e013dbb529 demo=false".into(),
		}
	}

	#[test]
	fn the_banner_line_names_the_engine_and_the_report_place() {
		assert_eq!(
			identity(false).banner_line(),
			"engine=pzr 0.1.0 rev=2f0adde game-build=42.22.0 e013dbb529 report=<ISSUES LINK NOT SET>"
		);
	}

	#[test]
	fn a_dirty_tree_is_said_after_the_revision() {
		assert!(
			identity(true)
				.banner_line()
				.contains("rev=2f0adde dirty game-build=")
		);
	}
}
