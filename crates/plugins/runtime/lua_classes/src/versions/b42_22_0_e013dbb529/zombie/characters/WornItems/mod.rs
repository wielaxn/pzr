//! The classes of the package `zombie.characters.WornItems`, one file per class: the body locations the clothes are worn in.

#[path = "BodyLocation.rs"]
pub mod body_location;
#[path = "BodyLocationGroup.rs"]
pub mod body_location_group;
#[path = "BodyLocations.rs"]
pub mod body_locations;
#[path = "WornItem.rs"]
pub mod worn_item;
#[path = "WornItems.rs"]
#[allow(
	clippy::module_inception,
	reason = "the module mirrors the Lua package and the class of the same name"
)]
pub mod worn_items;
