//! The stock's seven levels (spec LG2) and the words its lines start with.

/// The stock's scale, lowest first. A category at level `L` writes a line of level `S` when `S >= L`; `Off` writes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum StockLevel {
	Trace = 0,
	Noise = 1,
	Debug = 2,
	General = 3,
	Warning = 4,
	Error = 5,
	Off = 6,
}

/// The levels a configuration printout lists, in its order (spec LG10).
pub const PRINTOUT_ORDER: [StockLevel; 6] = [
	StockLevel::Trace,
	StockLevel::Noise,
	StockLevel::Debug,
	StockLevel::General,
	StockLevel::Warning,
	StockLevel::Error,
];

impl StockLevel {
	/// The seven-character word a line starts with; `Off` has none, a line is never written at it.
	pub const fn word(self) -> &'static str {
		match self {
			StockLevel::Trace => "TRACE: ",
			StockLevel::Noise => "NOISE: ",
			StockLevel::Debug => "DEBUG: ",
			StockLevel::General => "LOG  : ",
			StockLevel::Warning => "WARN : ",
			StockLevel::Error => "ERROR: ",
			StockLevel::Off => "",
		}
	}

	/// The name a configuration printout and the Lua surface use.
	pub const fn name(self) -> &'static str {
		match self {
			StockLevel::Trace => "Trace",
			StockLevel::Noise => "Noise",
			StockLevel::Debug => "Debug",
			StockLevel::General => "General",
			StockLevel::Warning => "Warning",
			StockLevel::Error => "Error",
			StockLevel::Off => "Off",
		}
	}

	/// True when a category at `self` writes a line of level `line`.
	pub const fn writes(self, line: StockLevel) -> bool {
		!matches!(self, StockLevel::Off)
			&& !matches!(line, StockLevel::Off)
			&& line as u8 >= self as u8
	}

	pub(crate) const fn from_index(index: u8) -> StockLevel {
		match index {
			0 => StockLevel::Trace,
			1 => StockLevel::Noise,
			2 => StockLevel::Debug,
			3 => StockLevel::General,
			4 => StockLevel::Warning,
			5 => StockLevel::Error,
			_ => StockLevel::Off,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_words_are_seven_characters() {
		for level in PRINTOUT_ORDER {
			assert_eq!(level.word().len(), 7, "{level:?}");
		}
	}

	#[test]
	fn a_category_writes_its_own_level_and_above() {
		assert!(StockLevel::General.writes(StockLevel::General));
		assert!(StockLevel::General.writes(StockLevel::Error));
		assert!(!StockLevel::General.writes(StockLevel::Debug));
		assert!(!StockLevel::Warning.writes(StockLevel::General));
	}

	#[test]
	fn off_writes_nothing() {
		assert!(!StockLevel::Off.writes(StockLevel::Error));
	}

	#[test]
	fn index_round_trips() {
		for level in PRINTOUT_ORDER {
			assert_eq!(StockLevel::from_index(level as u8), level);
		}
	}
}
