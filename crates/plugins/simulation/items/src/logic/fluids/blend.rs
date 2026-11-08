//! L4: which fluids may share a container.

use pz_data_items::fluids::BlendFilter;

use super::book::{FluidBook, FluidId, FluidInfo};
use crate::logic::quirks::Quirks;

/// Whether `filter` lets `fluid` through when it is read as a whitelist (listed fluids and categories allowed) or as
/// a blacklist (the opposite). A filter with no names and no categories is empty (quirk Q085).
fn filter_allows(
	filter: &BlendFilter,
	fluid: &FluidInfo,
	is_whitelist: bool,
	quirks: &Quirks,
) -> bool {
	let is_empty = filter.fluids.is_empty() && filter.categories.is_empty();
	if is_empty {
		return !is_whitelist || quirks.empty_blend_list_allows_everything;
	}
	let name_matches = filter.fluids.is_empty() || filter.fluids.contains(&fluid.name);
	let category_matches = filter.categories.is_empty()
		|| filter.categories.iter().any(|category| fluid.categories.contains(category));
	let listed = name_matches && category_matches;
	listed == is_whitelist
}

/// Whether `owner`'s blend lists allow `other` into a container with it. A fluid always blends with itself.
pub fn allows(
	book: &FluidBook,
	owner: FluidId,
	other: FluidId,
	quirks: &Quirks,
) -> bool {
	if owner == other {
		return true;
	}
	let owner_info = book.info(owner);
	let other_info = book.info(other);
	let white_ok = owner_info
		.whitelist
		.as_ref()
		.is_none_or(|filter| filter_allows(filter, other_info, true, quirks));
	let black_ok = owner_info
		.blacklist
		.as_ref()
		.is_none_or(|filter| filter_allows(filter, other_info, false, quirks));
	white_ok && black_ok
}

/// L4: two fluids may share a container when each one's lists allow the other.
pub fn can_blend(
	book: &FluidBook,
	first: FluidId,
	second: FluidId,
	quirks: &Quirks,
) -> bool {
	allows(book, first, second, quirks) && allows(book, second, first, quirks)
}
