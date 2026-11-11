//! Which worn items another item's location hides, and which use their alternate model. spec: render.models.assembly.001 MA3.
//!
//! The matrices are the ones the game's Lua builds into the body-location group (`setHideModel`, `setAltModel`); the engine only asks them.

use crate::logic::looks::dressing::locations::BodyLocations;
use crate::logic::looks::dressing::worn::WornItem;

/// MA3: another worn item's location hides this item's model.
pub fn is_hidden(
	item: &WornItem,
	worn: &[WornItem],
	locations: &BodyLocations,
) -> bool {
	others(item, worn).any(|other| locations.hides_model(other.location_index, item.location_index))
}

/// MA3: another worn item's location makes this item use its alternate model.
pub fn uses_alt_model(
	item: &WornItem,
	worn: &[WornItem],
	locations: &BodyLocations,
) -> bool {
	others(item, worn)
		.any(|other| locations.makes_alt_model(other.location_index, item.location_index))
}

/// The worn items other than this one (an item never hides or changes itself).
fn others<'a>(
	item: &'a WornItem,
	worn: &'a [WornItem],
) -> impl Iterator<Item = &'a WornItem> {
	worn.iter().filter(move |other| !std::ptr::eq(*other, item))
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::looks::dressing::colour::Tint;

	fn item(
		location: &str,
		index: usize,
	) -> WornItem {
		WornItem {
			item_type: format!("Base.{location}"),
			location: location.to_owned(),
			location_index: index,
			clothing_item_name: location.to_owned(),
			hue: 0.0,
			tint: Tint::WHITE,
			base_texture: -1,
			texture_choice: -1,
			decal: None,
		}
	}

	fn slots() -> BodyLocations {
		let mut locations = BodyLocations::default();
		for id in ["wrist", "jacket", "calf", "pants"] {
			locations.add_location(id, false);
		}
		locations.set_hide_model("jacket", "wrist");
		locations.set_alt_model("pants", "calf");
		locations
	}

	#[test]
	fn a_jacket_hides_a_wrist_item_and_pants_give_the_calf_item_its_alternate() {
		let locations = slots();
		let worn = [item("wrist", 0), item("jacket", 1), item("calf", 2), item("pants", 3)];
		assert!(is_hidden(&worn[0], &worn, &locations));
		assert!(!is_hidden(&worn[1], &worn, &locations));
		assert!(uses_alt_model(&worn[2], &worn, &locations));
		assert!(!uses_alt_model(&worn[3], &worn, &locations));
	}

	#[test]
	fn without_the_other_item_nothing_changes() {
		let locations = slots();
		let worn = [item("wrist", 0), item("calf", 2)];
		assert!(!is_hidden(&worn[0], &worn, &locations));
		assert!(!uses_alt_model(&worn[1], &worn, &locations));
	}
}
