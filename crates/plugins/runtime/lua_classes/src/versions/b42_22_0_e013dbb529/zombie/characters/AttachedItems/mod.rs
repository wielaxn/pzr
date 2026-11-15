//! The classes of the package `zombie.characters.AttachedItems`, one file per class: the locations items hang on and what hangs on a character.

#[path = "AttachedItem.rs"]
pub mod attached_item;
#[path = "AttachedItems.rs"]
#[allow(
	clippy::module_inception,
	reason = "the module mirrors the Lua package and the class of the same name"
)]
pub mod attached_items;
#[path = "AttachedLocation.rs"]
pub mod attached_location;
#[path = "AttachedLocationGroup.rs"]
pub mod attached_location_group;
#[path = "AttachedLocations.rs"]
pub mod attached_locations;
