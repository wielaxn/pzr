//! The state of an object nobody has touched, worked out from its tile (spec `spec/data/map-files.md` O9, `spec/render/objects.md`
//! R-dooropen, `spec/render/lighting.md` Li7, `spec/sim/doors-windows.md` D2).

use super::ObjectState;
use super::door::DoorState;
use super::window::WindowState;
use crate::objects::ObjectKind;
use crate::tiles::TileCatalog;
use crate::view::SpriteId;

/// The tile flag of the picture of an open door.
const OPEN_DOOR_FLAG: &str = "open";
/// The tile property of the picture of a curtain that is drawn shut.
const CLOSED_CURTAIN_PROPERTY: &str = "IsClosedState";
/// LS-S5: a light switch whose tile has light data is a lamp, and every lamp is on when a world starts (408 of 408 observed).
const LAMP_PROPERTY: &str = "lightR";
/// D2: a door sprite with either property takes no barricade.
const NO_BARRICADE_PROPERTIES: [&str; 2] = ["GarageDoor", "DoubleDoor"];

impl ObjectState {
	/// The state of an untouched object of this kind showing this sprite: a door open when its picture is the open one and unlocked
	/// (the map does not say how a door is locked), a window shut and whole, a curtain open unless its picture is the drawn one, a lamp on
	/// and a room switch off (the light of a room is the room's state, `lighting-switches.md` LS-S1).
	pub fn initial_of(
		tiles: &TileCatalog,
		kind: ObjectKind,
		sprite: SpriteId,
	) -> ObjectState {
		let definition = tiles.sprite(sprite);
		let has_flag = |flag: &str| definition.is_some_and(|d| d.has_flag(flag));
		let has_property = |key: &str| definition.is_some_and(|d| d.property(key).is_some());
		match kind {
			ObjectKind::Door => ObjectState::Door(DoorState {
				open: has_flag(OPEN_DOOR_FLAG),
				..DoorState::default()
			}),
			ObjectKind::Window => ObjectState::Window(WindowState::default()),
			ObjectKind::Curtain => ObjectState::Curtain {
				open: !has_property(CLOSED_CURTAIN_PROPERTY),
			},
			ObjectKind::LightSwitch => ObjectState::LightSwitch {
				on: has_property(LAMP_PROPERTY),
			},
			_ => ObjectState::Plain,
		}
	}
}

/// D2: whether a barricade may be put on an object showing this sprite: windows always, doors unless the sprite is a garage door or one
/// leaf of a double door.
pub fn barricade_is_allowed(
	tiles: &TileCatalog,
	sprite: SpriteId,
) -> bool {
	tiles.sprite(sprite).is_none_or(|definition| {
		NO_BARRICADE_PROPERTIES.iter().all(|key| definition.property(key).is_none())
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::fake::flat_catalog;

	fn tiles() -> TileCatalog {
		flat_catalog(&[
			("door_shut", &["doorN"], &[]),
			("door_open", &["doorN", "open"], &[]),
			("garage_door", &["doorN"], &["GarageDoor"]),
			("double_door", &["doorN"], &["DoubleDoor"]),
			("curtain_drawn", &["attachedN"], &["IsClosedState"]),
			("curtain_open", &["attachedN"], &[]),
			("lighting_outdoor_01_41", &[], &["lightR"]),
			("lighting_outdoor_01_5", &[], &["lightR", "streetlight"]),
			("lighting_indoor_01_lamp", &[], &["lightR"]),
			("lighting_indoor_01_2", &[], &[]),
		])
	}

	fn initial(
		tiles: &TileCatalog,
		kind: ObjectKind,
		name: &str,
	) -> ObjectState {
		ObjectState::initial_of(tiles, kind, tiles.id(name).expect("a tile"))
	}

	// spec: map-files O9 (doors are shut), render objects R-dooropen (the open picture is the open flag).
	#[test]
	fn a_door_is_open_exactly_when_its_picture_is_the_open_one() {
		let tiles = tiles();
		let open = |name| match initial(&tiles, ObjectKind::Door, name) {
			ObjectState::Door(door) => door.open,
			other => panic!("{other:?}"),
		};
		assert!(!open("door_shut"));
		assert!(open("door_open"));
	}

	// spec: doors-windows W5 (a curtain starts open), vision V10 (the drawn picture is closed).
	#[test]
	fn a_curtain_is_drawn_exactly_when_its_picture_is_the_drawn_one() {
		let tiles = tiles();
		assert_eq!(
			initial(&tiles, ObjectKind::Curtain, "curtain_open"),
			ObjectState::Curtain {
				open: true
			}
		);
		assert_eq!(
			initial(&tiles, ObjectKind::Curtain, "curtain_drawn"),
			ObjectState::Curtain {
				open: false
			}
		);
	}

	// spec: lighting-switches LS-S5.
	#[test]
	fn every_lamp_starts_on_and_a_room_switch_off() {
		let tiles = tiles();
		let on = |name| initial(&tiles, ObjectKind::LightSwitch, name);
		let lit = ObjectState::LightSwitch {
			on: true,
		};
		assert_eq!(on("lighting_outdoor_01_41"), lit);
		assert_eq!(on("lighting_outdoor_01_5"), lit);
		assert_eq!(on("lighting_indoor_01_lamp"), lit);
		assert_eq!(
			on("lighting_indoor_01_2"),
			ObjectState::LightSwitch {
				on: false
			}
		);
	}

	// spec: doors-windows D2.
	#[test]
	fn garage_and_double_doors_take_no_barricade() {
		let tiles = tiles();
		let allowed = |name| barricade_is_allowed(&tiles, tiles.id(name).expect("a tile"));
		assert!(allowed("door_shut"));
		assert!(!allowed("garage_door"));
		assert!(!allowed("double_door"));
	}
}
