//! The five levels of the facade.

use crate::stock_level::StockLevel;

/// How loud a call is. A smaller number is more important; a filter at level `L` lets through every call at `L` or a smaller number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Level {
	Error = 1,
	Warn = 2,
	Info = 3,
	Debug = 4,
	Trace = 5,
}

impl Level {
	/// Lower-case name, as the native set and the settings write it.
	pub const fn name(self) -> &'static str {
		match self {
			Level::Error => "error",
			Level::Warn => "warn",
			Level::Info => "info",
			Level::Debug => "debug",
			Level::Trace => "trace",
		}
	}

	/// Upper-case name padded to five characters, for the native text line.
	pub const fn padded_word(self) -> &'static str {
		match self {
			Level::Error => "ERROR",
			Level::Warn => "WARN ",
			Level::Info => "INFO ",
			Level::Debug => "DEBUG",
			Level::Trace => "TRACE",
		}
	}

	/// The level of the stock's seven-level scale this call is written at in the compat set (spec LG3): `info` is the stock's General.
	pub const fn stock(self) -> StockLevel {
		match self {
			Level::Error => StockLevel::Error,
			Level::Warn => StockLevel::Warning,
			Level::Info => StockLevel::General,
			Level::Debug => StockLevel::Debug,
			Level::Trace => StockLevel::Trace,
		}
	}

	/// True when a filter that lets through everything up to `limit` lets this level through.
	pub const fn passes(self, limit: Level) -> bool {
		self as u8 <= limit as u8
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_filter_lets_through_the_levels_up_to_its_own() {
		assert!(Level::Error.passes(Level::Info));
		assert!(Level::Info.passes(Level::Info));
		assert!(!Level::Debug.passes(Level::Info));
	}

	#[test]
	fn levels_map_to_the_stock_scale() {
		assert_eq!(Level::Info.stock(), StockLevel::General);
		assert_eq!(Level::Warn.stock(), StockLevel::Warning);
		assert_eq!(Level::Trace.stock(), StockLevel::Trace);
	}
}
