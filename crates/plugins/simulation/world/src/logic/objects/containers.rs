//! The containers an object gets from its sprite (spec containers-moveables.md C1 to C4, map-files.md O13) and which of two a click picks (world-containers.md WC2).

/// C4 and O13: container types that make no container (the fruit bushes and corn are picked, not opened).
const NO_CONTAINER_TYPES: [&str; 6] =
	["fruitbusha", "fruitbushb", "fruitbushc", "fruitbushd", "fruitbushe", "corn"];
/// C1: a container whose sprite names no capacity holds this much.
pub const DEFAULT_CONTAINER_CAPACITY: i32 = 50;
/// O13: a freezer part whose sprite names no capacity holds this much.
pub const DEFAULT_FREEZER_CAPACITY: i32 = 15;
/// C1, C3: the container types that are fridges by their name, and the type of the second container of a fridge.
const FRIDGE_TYPE: &str = "fridge";
pub const FREEZER_TYPE: &str = "freezer";
/// WC2: a click in the upper half of an object's picture picks the second container.
const UPPER_HALF_SHARE: f32 = 0.5;

/// What one container of an object is made like: read from the sprite's properties, before any item is put in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainerSpec {
	/// The container's type text (`fridge`, `counter`, `freezer`).
	pub kind: String,
	pub capacity: i32,
	/// C1: set by the sprite's `IsFridge` property or the type `fridge`; never set on the freezer part (C3).
	pub fridge: bool,
	/// C3: set on the second container of a fridge with a freezer part.
	pub freezer: bool,
	/// C1: the four sounds, as the sprite names them.
	pub put_sound: Option<String>,
	pub take_sound: Option<String>,
	pub open_sound: Option<String>,
	pub close_sound: Option<String>,
	/// Where the container sits in the furniture (`High`, `Low`): the sprite's `ContainerPosition`.
	pub position: Option<String>,
	/// C3: the freezer part's place (`High`, `Low`): the sprite's `FreezerPosition`.
	pub freezer_position: Option<String>,
}

/// The containers a sprite makes, 0 to 2, in index order: the sprite's own container (C1), then the freezer part of a sprite with the `Freezer` property
/// (C3; when the sprite has no container of its own the freezer part is the only one, O13). `container_type` is the sprite's `container` property when the
/// sprite has the `container` flag; `property` reads any other property of the sprite.
pub fn containers_of_sprite<'a>(
	container_type: Option<&str>,
	property: impl Fn(&str) -> Option<&'a str>,
) -> Vec<ContainerSpec> {
	let mut containers = Vec::new();
	if let Some(kind) = container_type.filter(|kind| !NO_CONTAINER_TYPES.contains(kind)) {
		containers.push(own_container(kind, &property));
	}
	if property("Freezer").is_some() {
		containers.push(freezer_part(&property));
	}
	containers
}

fn own_container<'a>(
	kind: &str,
	property: &impl Fn(&str) -> Option<&'a str>,
) -> ContainerSpec {
	ContainerSpec {
		kind: kind.to_owned(),
		capacity: whole_number(property("ContainerCapacity")).unwrap_or(DEFAULT_CONTAINER_CAPACITY),
		fridge: property("IsFridge").is_some() || kind == FRIDGE_TYPE,
		freezer: false,
		put_sound: text_of(property("ContainerPutSound")),
		take_sound: text_of(property("ContainerTakeSound")),
		open_sound: text_of(property("ContainerOpenSound")),
		close_sound: text_of(property("ContainerCloseSound")),
		position: text_of(property("ContainerPosition")),
		freezer_position: None,
	}
}

fn freezer_part<'a>(property: &impl Fn(&str) -> Option<&'a str>) -> ContainerSpec {
	ContainerSpec {
		kind: FREEZER_TYPE.to_owned(),
		capacity: whole_number(property("FreezerCapacity")).unwrap_or(DEFAULT_FREEZER_CAPACITY),
		fridge: false,
		freezer: true,
		put_sound: None,
		take_sound: None,
		open_sound: None,
		close_sound: None,
		position: None,
		freezer_position: text_of(property("FreezerPosition")),
	}
}

fn whole_number(text: Option<&str>) -> Option<i32> {
	text?.trim().parse().ok()
}

/// A property's text, or none when the property is absent or a bare flag.
fn text_of(text: Option<&str>) -> Option<String> {
	text.filter(|text| !text.is_empty()).map(str::to_owned)
}

/// WC2: which container of an object a click picks, by the click's height inside the object's picture. `from_top` is the distance of the click from the
/// picture's top edge and `picture_height` the picture's height, both in screen pixels. An object with fewer than two containers answers its first; with
/// two, a click in the upper half answers the second (the freezer) and any other click the first.
pub fn container_clicked_on(
	container_count: usize,
	from_top: f32,
	picture_height: f32,
) -> usize {
	let in_upper_half = (0.0..picture_height * UPPER_HALF_SHARE).contains(&from_top);
	usize::from(container_count >= 2 && in_upper_half)
}

#[cfg(test)]
mod tests {
	use std::collections::HashMap;

	use super::*;

	fn spec(
		kind: Option<&str>,
		properties: &[(&str, &str)],
	) -> Vec<ContainerSpec> {
		let table: HashMap<&str, &str> = properties.iter().copied().collect();
		containers_of_sprite(kind, |name| table.get(name).copied())
	}

	#[test]
	fn a_plain_container_has_the_default_capacity_and_no_sounds() {
		let made = spec(Some("counter"), &[]);
		assert_eq!(made.len(), 1);
		let counter = &made[0];
		assert_eq!(
			(counter.kind.as_str(), counter.capacity),
			("counter", DEFAULT_CONTAINER_CAPACITY)
		);
		assert!(!counter.fridge && !counter.freezer);
		assert_eq!(counter.put_sound, None);
	}

	#[test]
	fn the_sprites_capacity_sounds_and_position_are_kept() {
		let made = spec(
			Some("stove"),
			&[
				("ContainerCapacity", "15"),
				("ContainerPutSound", "StoveTransferItem"),
				("ContainerOpenSound", "StoveDoorOpen"),
				("ContainerPosition", "Low"),
			],
		);
		let stove = &made[0];
		assert_eq!(stove.capacity, 15);
		assert_eq!(stove.put_sound.as_deref(), Some("StoveTransferItem"));
		assert_eq!(stove.open_sound.as_deref(), Some("StoveDoorOpen"));
		assert_eq!(stove.take_sound, None);
		assert_eq!(stove.position.as_deref(), Some("Low"));
	}

	#[test]
	fn a_fridge_is_a_fridge_by_its_type_or_by_the_property() {
		assert!(spec(Some("fridge"), &[])[0].fridge);
		assert!(spec(Some("displaycasebutcher"), &[("IsFridge", "")])[0].fridge);
		assert!(!spec(Some("counter"), &[])[0].fridge);
	}

	#[test]
	fn a_fridge_with_a_freezer_part_has_two_containers_and_the_second_is_the_freezer() {
		let made = spec(
			Some("fridge"),
			&[
				("ContainerCapacity", "40"),
				("Freezer", ""),
				("FreezerCapacity", "20"),
				("FreezerPosition", "High"),
			],
		);
		assert_eq!(made.len(), 2);
		assert_eq!((made[0].kind.as_str(), made[0].capacity, made[0].fridge), ("fridge", 40, true));
		let freezer = &made[1];
		assert_eq!((freezer.kind.as_str(), freezer.capacity), ("freezer", 20));
		assert!(freezer.freezer && !freezer.fridge);
		assert_eq!(freezer.freezer_position.as_deref(), Some("High"));
	}

	#[test]
	fn a_freezer_part_without_a_capacity_holds_the_default_and_is_alone_when_the_sprite_has_no_container()
	 {
		let made = spec(None, &[("Freezer", "")]);
		assert_eq!(made.len(), 1);
		assert_eq!(
			(made[0].kind.as_str(), made[0].capacity),
			("freezer", DEFAULT_FREEZER_CAPACITY)
		);
	}

	#[test]
	fn fruit_bushes_and_corn_make_no_container() {
		for kind in ["fruitbusha", "fruitbushe", "corn"] {
			assert!(spec(Some(kind), &[("ContainerCapacity", "9")]).is_empty());
		}
		assert!(spec(None, &[]).is_empty());
	}

	#[test]
	fn a_click_in_the_upper_half_picks_the_second_container_only_when_there_is_one() {
		assert_eq!(container_clicked_on(2, 10.0, 100.0), 1);
		assert_eq!(container_clicked_on(2, 49.9, 100.0), 1);
		assert_eq!(container_clicked_on(2, 50.0, 100.0), 0);
		assert_eq!(container_clicked_on(2, 99.0, 100.0), 0);
		assert_eq!(container_clicked_on(1, 10.0, 100.0), 0);
		assert_eq!(container_clicked_on(0, 10.0, 100.0), 0);
	}

	#[test]
	fn a_click_outside_the_picture_picks_the_first_container() {
		assert_eq!(container_clicked_on(2, -5.0, 100.0), 0);
		assert_eq!(container_clicked_on(2, 120.0, 100.0), 0);
	}
}
