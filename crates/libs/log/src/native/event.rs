//! One line for the native set.

use crate::level::Level;

/// A line with every fact the native set writes. A Rust call fills the source fields from its call site; a Lua line (task L5) fills
/// them from the Lua caller. Unknown text fields are empty.
#[derive(Debug, Clone, Copy)]
pub struct NativeEvent<'a> {
	/// The call's level.
	pub level: Level,
	/// The native category.
	pub category: &'a str,
	/// The stock category the same line goes to in the compat set, if any.
	pub stock_category: Option<&'a str>,
	/// The Rust module path.
	pub module_path: &'a str,
	/// The file, as the compiler or the Lua loader spells it.
	pub file: &'a str,
	/// The line in the file.
	pub line: u32,
	/// The function.
	pub function: &'a str,
	/// The type of the `impl` block.
	pub type_name: &'a str,
	/// The trait of the `impl` block.
	pub trait_name: &'a str,
	/// The message.
	pub message: &'a str,
	/// The simulation tick.
	pub tick: u64,
	/// The frame.
	pub frame: u64,
	/// Milliseconds since the logger started.
	pub elapsed_ms: u64,
}
