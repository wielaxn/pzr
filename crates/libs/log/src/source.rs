//! What is known about a log call when the code is compiled.

use crate::category::Category;
use crate::level::Level;
use crate::source_facts::SourceFacts;

/// The static facts of one call site: category, level, module path, file and line (all from the compiler) and the function that gives
/// the rest through its path (`SourceFacts`). Nothing here is computed at run time except the facts, once, when a filter asks.
#[derive(Debug)]
pub struct Source {
	/// The call's category.
	pub category: Category,
	/// The call's level.
	pub level: Level,
	/// The module path of the call.
	pub module_path: &'static str,
	/// The file of the call, as the compiler spells it (relative to the workspace).
	pub file: &'static str,
	/// The line of the call.
	pub line: u32,
	marker_path: fn() -> &'static str,
}

impl Source {
	/// Builds the source of a call site; the macros call it in a `static`.
	pub const fn new(
		category: Category,
		level: Level,
		module_path: &'static str,
		file: &'static str,
		line: u32,
		marker_path: fn() -> &'static str,
	) -> Source {
		Source {
			category,
			level,
			module_path,
			file,
			line,
			marker_path,
		}
	}

	/// Reads function, type and trait from the compiler's path of the marker function.
	pub fn facts(&self) -> SourceFacts {
		SourceFacts::parse((self.marker_path)(), self.module_path)
	}
}
