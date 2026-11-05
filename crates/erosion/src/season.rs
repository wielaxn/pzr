//! The four seasons and the season of a date as the pictures see it (spec `spec/data/erosion.md`, R40, R44).

/// A season. The numbers are the season ids of the game (R40).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Season {
	Spring,
	Summer,
	Autumn,
	Winter,
}

impl Season {
	/// R40: 1 spring, 2 summer, 4 autumn, 5 winter.
	pub fn id(self) -> u8 {
		match self {
			Season::Spring => 1,
			Season::Summer => 2,
			Season::Autumn => 4,
			Season::Winter => 5,
		}
	}

	/// The season with this id, if it is one of the four.
	pub fn from_id(id: i64) -> Option<Season> {
		match id {
			1 => Some(Season::Spring),
			2 => Some(Season::Summer),
			4 => Some(Season::Autumn),
			5 => Some(Season::Winter),
			_ => None,
		}
	}

	/// The season before this one (the previous of winter is autumn, of spring is winter).
	pub fn previous(self) -> Season {
		match self {
			Season::Spring => Season::Winter,
			Season::Summer => Season::Spring,
			Season::Autumn => Season::Summer,
			Season::Winter => Season::Autumn,
		}
	}
}

/// The season of a date with the day number inside it and its length in days (R44).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeasonOnDate {
	pub season: Season,
	/// Days from the season's first date to this date.
	pub day: i32,
	/// Days from the season's first date to the next season's first date.
	pub length: i32,
}
