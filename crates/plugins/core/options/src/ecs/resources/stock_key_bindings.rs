//! The stock's key bindings (`Lua/keysB42.ini`) as read at start-up.

use std::path::PathBuf;

use crate::logic::key_file::parse_key_file;
use crate::types::stock_key_binding::StockKeyBinding;

/// The bindings the stock's file names. The file is written by the shipped Lua (the options screen); the engine only reads it, once. No
/// file (or a file of another version) gives no bindings at all, and each consumer then keeps the stock's own default for its actions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StockKeyBindings {
	bindings: Vec<StockKeyBinding>,
	path: Option<PathBuf>,
	skipped_lines: Vec<String>,
}

impl StockKeyBindings {
	/// No file: every action at the stock's default.
	pub fn defaults() -> StockKeyBindings {
		StockKeyBindings::default()
	}

	/// The bindings a file's text holds; no text is no file.
	pub fn from_file_text(
		path: Option<PathBuf>,
		text: Option<&str>,
	) -> StockKeyBindings {
		let parsed = text.map(parse_key_file).unwrap_or_default();
		StockKeyBindings {
			bindings: parsed.bindings,
			path,
			skipped_lines: parsed.skipped_lines,
		}
	}

	/// The bindings as a running client holds them (the table its options screen edits), in place of a file's.
	pub fn from_bindings(bindings: Vec<StockKeyBinding>) -> StockKeyBindings {
		StockKeyBindings {
			bindings,
			path: None,
			skipped_lines: Vec::new(),
		}
	}

	/// The binding of an action, by the file's name for it; none when the file does not name it.
	pub fn get(
		&self,
		name: &str,
	) -> Option<&StockKeyBinding> {
		self.bindings.iter().find(|binding| binding.name == name)
	}

	/// Every binding, in file order.
	pub fn bindings(&self) -> &[StockKeyBinding] {
		&self.bindings
	}

	/// The file these were read from, if one was named.
	pub fn path(&self) -> Option<&std::path::Path> {
		self.path.as_deref()
	}

	/// The lines of the file that were not bindings.
	pub fn skipped_lines(&self) -> &[String] {
		&self.skipped_lines
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn no_text_gives_no_bindings_and_a_binding_is_found_by_name() {
		assert!(StockKeyBindings::from_file_text(None, None).bindings().is_empty());
		let keys = StockKeyBindings::from_file_text(None, Some("VERSION=2\n[A]\nForward=key:17\n"));
		assert_eq!(keys.get("Forward").map(|b| b.key), Some(17));
		assert!(keys.get("Backward").is_none());
	}
}
