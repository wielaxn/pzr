//! The key of one seasonal light colour the scripts hand the manager: the part of the day, the kind of sky, the season and the side.

/// The part of the day a seasonal colour is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DayPart {
	Dawn,
	Day,
	Dusk,
}

/// Which colour of the seasonal table: the sky (warm, normal, cloudy), the season (0 to 3 as the scripts number them) and exterior or interior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SeasonColourKey {
	pub part: DayPart,
	pub sky: i32,
	pub season: i32,
	pub exterior: bool,
}
