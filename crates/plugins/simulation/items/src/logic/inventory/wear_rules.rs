//! What the group of body locations says about wearing: the order of the worn list and which locations push each other off (W1, W2).
//! The group is data the game's Lua builds, so the store asks for it through this trait.

/// The layering and exclusion of the locations a character wears things at.
pub trait WearRules {
	/// The place of the location in the group's order, inner to outer; `None` for a location the group does not have.
	fn position(
		&self,
		location: &str,
	) -> Option<usize>;

	/// Whether wearing at one location removes what is worn at the other (the relation is symmetric).
	fn excludes(
		&self,
		first: &str,
		second: &str,
	) -> bool;
}

/// No group at all: nothing is ordered and nothing excludes anything.
pub struct NoWearRules;

impl WearRules for NoWearRules {
	fn position(
		&self,
		_location: &str,
	) -> Option<usize> {
		None
	}

	fn excludes(
		&self,
		_first: &str,
		_second: &str,
	) -> bool {
		false
	}
}
