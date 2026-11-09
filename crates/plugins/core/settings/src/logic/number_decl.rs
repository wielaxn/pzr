//! The declaration of one number: a setting that is a quantity (a fade's length in seconds), not a yes or no.

/// One number, declared by the crate that owns it. The settings only carry the value; the owner clamps it to its range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NumberDecl {
	/// The name used in the `[numbers]` table and as `number.NAME=value` on the command line.
	pub name: &'static str,
	/// The value when none is given.
	pub default: f64,
	/// The smallest and the largest value the owner accepts; a value outside is brought to the nearest end.
	pub range: (f64, f64),
	/// One line, in gameplay terms, for the list.
	pub description: &'static str,
}
