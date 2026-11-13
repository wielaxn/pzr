//! The wear rules of the `Human` group of body locations the game's Lua builds: the order of the worn list and which locations exclude each other
//! (spec: sim/clothing.md W1, W2). Without the group (a host whose Lua has not defined it) nothing is ordered and nothing excludes anything.

use pz_actors::looks::dressing::locations::BodyLocations;
use pz_items::inventory::WearRules;

use crate::support::location_book::LocationBook;

/// The rules read from the book's `Human` group.
pub struct HumanWearRules<'a> {
	group: Option<&'a BodyLocations>,
}

impl<'a> HumanWearRules<'a> {
	pub fn new(book: &'a LocationBook) -> HumanWearRules<'a> {
		HumanWearRules {
			group: book.groups.human(),
		}
	}
}

impl WearRules for HumanWearRules<'_> {
	fn position(
		&self,
		location: &str,
	) -> Option<usize> {
		self.group?.index_of(location)
	}

	fn excludes(
		&self,
		first: &str,
		second: &str,
	) -> bool {
		let Some(group) = self.group else {
			return false;
		};
		match (group.index_of(first), group.index_of(second)) {
			(Some(a), Some(b)) => group.exclude_each_other(a, b),
			_ => false,
		}
	}
}
