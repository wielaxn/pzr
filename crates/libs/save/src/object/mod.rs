//! Objects on a square: the class byte, the common part and the extras of each class
//! (spec save.chunks.objects.001, C7 to C11).

mod common;
mod floor_item;
mod furniture;
mod machines;
mod mannequin;
mod player_built;

pub use common::{
	AttachedSprite, CommonObject, ObjectName, ObjectNames, OverlaySprite, SpriteName,
	WallBloodSplat,
};
pub use floor_item::{Barricade, FloorItem};
pub use furniture::{
	CompostBin, Curtain, Door, FeedingTrough, LightSwitch, Tree, TroughFood, Window,
};
pub use machines::{
	Barbecue, BatteryCharger, Dryer, Fire, Fireplace, Generator, Hutch, HutchBody, NestBox, Stove,
	Trap, Washer, WasherDryer,
};
pub use mannequin::{AnimalTrack, Mannequin};
pub use player_built::{PlayerBuilt, PlayerBuiltTraits};

use crate::error::{SaveError, SaveErrorKind, SaveResult};
use crate::item::{DeviceRecord, ItemKindSource, read_optional_device, write_optional_device};
use crate::reader::Reader;
use crate::writer::Writer;

const SPECIAL_LIST_BIT: u8 = 1 << 1;
const WORLD_ITEM_LIST_BIT: u8 = 1 << 2;
const LIST_BITS: u64 = (SPECIAL_LIST_BIT | WORLD_ITEM_LIST_BIT) as u64;

/// The serialise byte of an object that is saved with a class and a body.
const SERIALISED: u8 = 1;
/// The serialise byte of an object that does not serialise: nothing follows it (spec O4).
const NOT_SERIALISED: u8 = 0;

const CLASS_PLAIN: u8 = 0;
const CLASS_FLOOR_ITEM: u8 = 6;
const CLASS_JUKEBOX: u8 = 7;
const CLASS_CURTAIN: u8 = 8;
const CLASS_RADIO: u8 = 9;
const CLASS_TELEVISION: u8 = 10;
const CLASS_BARBECUE: u8 = 12;
const CLASS_CLOTHES_DRYER: u8 = 13;
const CLASS_CLOTHES_WASHER: u8 = 14;
const CLASS_FIREPLACE: u8 = 15;
const CLASS_STOVE: u8 = 16;
const CLASS_DOOR: u8 = 17;
const CLASS_PLAYER_BUILT: u8 = 18;
const CLASS_TRAP: u8 = 19;
const CLASS_BROKEN_GLASS: u8 = 20;
const CLASS_BATTERY_CHARGER: u8 = 21;
const CLASS_GENERATOR: u8 = 22;
const CLASS_COMPOST_BIN: u8 = 23;
const CLASS_MANNEQUIN: u8 = 24;
const CLASS_WINDOW: u8 = 26;
const CLASS_BARRICADE: u8 = 27;
const CLASS_TREE: u8 = 28;
const CLASS_LIGHT_SWITCH: u8 = 29;
const CLASS_FIRE: u8 = 32;
const CLASS_COMBINED_WASHER_DRYER: u8 = 34;
const CLASS_STACKED_WASHER_DRYER: u8 = 35;
const CLASS_FEEDING_TROUGH: u8 = 37;
const CLASS_HUTCH: u8 = 38;
const CLASS_ANIMAL_TRACK: u8 = 39;
const CLASS_BUTCHER_HOOK: u8 = 40;
const CLASS_WINDOW_FRAME: u8 = 41;

/// What kind of object a tile object is, with the state that kind adds.
#[derive(Debug, Clone, PartialEq)]
pub enum ObjectKind {
	/// Floors, walls and furniture without state.
	Plain,
	/// A jukebox.
	Jukebox,
	/// Broken glass.
	BrokenGlass,
	/// A curtain.
	Curtain(Curtain),
	/// A radio and its device state, if it has one.
	Radio(Option<DeviceRecord>),
	/// A television and its device state, if it has one.
	Television(Option<DeviceRecord>),
	/// A barbecue.
	Barbecue(Barbecue),
	/// A clothes dryer.
	ClothesDryer(Dryer),
	/// A clothes washer.
	ClothesWasher(Washer),
	/// A fireplace.
	Fireplace(Fireplace),
	/// A stove.
	Stove(Stove),
	/// A door.
	Door(Door),
	/// A player-built object.
	PlayerBuilt(Box<PlayerBuilt>),
	/// A trap.
	Trap(Box<Trap>),
	/// A car battery charger.
	BatteryCharger(Box<BatteryCharger>),
	/// A generator.
	Generator(Generator),
	/// A compost bin.
	CompostBin(CompostBin),
	/// A shop mannequin.
	Mannequin(Box<Mannequin>),
	/// A window.
	Window(Window),
	/// A tree.
	Tree(Tree),
	/// A light switch.
	LightSwitch(LightSwitch),
	/// A fire.
	Fire(Fire),
	/// A combined washer-dryer.
	CombinedWasherDryer(WasherDryer),
	/// A washer stacked on a dryer.
	StackedWasherDryer(WasherDryer),
	/// A feeding trough.
	FeedingTrough(FeedingTrough),
	/// An animal hutch.
	Hutch(Box<Hutch>),
	/// A track an animal left.
	AnimalTrack(AnimalTrack),
	/// A butcher hook.
	ButcherHook,
	/// A window frame; the flag says it faces north.
	WindowFrame {
		/// Faces north.
		north: bool,
	},
}

/// An ordinary object: the common part and the extras of its kind.
#[derive(Debug, Clone, PartialEq)]
pub struct TileObject {
	/// Sprite, names, containers and mod data.
	pub common: CommonObject,
	/// The kind and its state.
	pub kind: ObjectKind,
}

/// The body of one object, by class.
#[derive(Debug, Clone, PartialEq)]
pub enum ObjectBody {
	/// An ordinary object.
	Tile(Box<TileObject>),
	/// An item lying on the floor.
	FloorItem(Box<FloorItem>),
	/// A barricade.
	Barricade(Barricade),
	/// An object that does not serialise: only its flag byte and a zero byte are in the file.
	NotSaved,
}

/// One entry of a square's object list.
#[derive(Debug, Clone, PartialEq)]
pub struct SquareObject {
	/// Also in the square's special-object list.
	pub in_special_list: bool,
	/// Also in the square's world-item list.
	pub in_world_item_list: bool,
	/// The object.
	pub body: ObjectBody,
}

impl SquareObject {
	/// Reads one object record: list flags, serialise byte, class id, body.
	pub fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let list_flags = reader.u8()?;
		reader.check_flags("square object flags", list_flags as u64, LIST_BITS)?;
		let body = match reader.u8()? {
			NOT_SERIALISED => ObjectBody::NotSaved,
			SERIALISED => read_serialised_body(reader, kinds)?,
			_ => return Err(reader.error(SaveErrorKind::Invalid("object serialise byte"))),
		};
		Ok(Self {
			in_special_list: list_flags & SPECIAL_LIST_BIT != 0,
			in_world_item_list: list_flags & WORLD_ITEM_LIST_BIT != 0,
			body,
		})
	}

	/// Writes one object record.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		let list_flags = (if self.in_special_list {
			SPECIAL_LIST_BIT
		} else {
			0
		}) | (if self.in_world_item_list {
			WORLD_ITEM_LIST_BIT
		} else {
			0
		});
		writer.u8(list_flags);
		if matches!(self.body, ObjectBody::NotSaved) {
			writer.u8(NOT_SERIALISED);
			return Ok(());
		}
		writer.u8(SERIALISED);
		match &self.body {
			ObjectBody::NotSaved => Ok(()),
			ObjectBody::FloorItem(item) => {
				writer.u8(CLASS_FLOOR_ITEM);
				item.write(writer)
			}
			ObjectBody::Barricade(barricade) => {
				writer.u8(CLASS_BARRICADE);
				barricade.write(writer)
			}
			ObjectBody::Tile(tile) => {
				writer.u8(tile.kind.class_id());
				tile.common.write(writer)?;
				tile.kind.write(writer)
			}
		}
	}
}

impl ObjectKind {
	/// The class id stored in the file.
	pub fn class_id(&self) -> u8 {
		match self {
			Self::Plain => CLASS_PLAIN,
			Self::Jukebox => CLASS_JUKEBOX,
			Self::BrokenGlass => CLASS_BROKEN_GLASS,
			Self::Curtain(_) => CLASS_CURTAIN,
			Self::Radio(_) => CLASS_RADIO,
			Self::Television(_) => CLASS_TELEVISION,
			Self::Barbecue(_) => CLASS_BARBECUE,
			Self::ClothesDryer(_) => CLASS_CLOTHES_DRYER,
			Self::ClothesWasher(_) => CLASS_CLOTHES_WASHER,
			Self::Fireplace(_) => CLASS_FIREPLACE,
			Self::Stove(_) => CLASS_STOVE,
			Self::Door(_) => CLASS_DOOR,
			Self::PlayerBuilt(_) => CLASS_PLAYER_BUILT,
			Self::Trap(_) => CLASS_TRAP,
			Self::BatteryCharger(_) => CLASS_BATTERY_CHARGER,
			Self::Generator(_) => CLASS_GENERATOR,
			Self::CompostBin(_) => CLASS_COMPOST_BIN,
			Self::Mannequin(_) => CLASS_MANNEQUIN,
			Self::Window(_) => CLASS_WINDOW,
			Self::Tree(_) => CLASS_TREE,
			Self::LightSwitch(_) => CLASS_LIGHT_SWITCH,
			Self::Fire(_) => CLASS_FIRE,
			Self::CombinedWasherDryer(_) => CLASS_COMBINED_WASHER_DRYER,
			Self::StackedWasherDryer(_) => CLASS_STACKED_WASHER_DRYER,
			Self::FeedingTrough(_) => CLASS_FEEDING_TROUGH,
			Self::Hutch(_) => CLASS_HUTCH,
			Self::AnimalTrack(_) => CLASS_ANIMAL_TRACK,
			Self::ButcherHook => CLASS_BUTCHER_HOOK,
			Self::WindowFrame { .. } => CLASS_WINDOW_FRAME,
		}
	}

	fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		match self {
			Self::Plain | Self::Jukebox | Self::BrokenGlass | Self::ButcherHook => {}
			Self::Curtain(curtain) => curtain.write(writer),
			Self::Radio(device) | Self::Television(device) => {
				write_optional_device(writer, device)?
			}
			Self::Barbecue(barbecue) => barbecue.write(writer),
			Self::ClothesDryer(dryer) => dryer.write(writer),
			Self::ClothesWasher(washer) => washer.write(writer),
			Self::Fireplace(fireplace) => fireplace.write(writer),
			Self::Stove(stove) => stove.write(writer),
			Self::Door(door) => door.write(writer),
			Self::PlayerBuilt(built) => built.write(writer)?,
			Self::Trap(trap) => trap.write(writer)?,
			Self::BatteryCharger(charger) => charger.write(writer)?,
			Self::Generator(generator) => generator.write(writer),
			Self::CompostBin(bin) => bin.write(writer),
			Self::Mannequin(mannequin) => mannequin.write(writer)?,
			Self::Window(window) => window.write(writer),
			Self::Tree(tree) => {
				writer.i8(tree.log_yield);
				writer.i8(tree.damage_tenths);
			}
			Self::LightSwitch(switch) => switch.write(writer)?,
			Self::Fire(fire) => fire.write(writer),
			Self::CombinedWasherDryer(machine) | Self::StackedWasherDryer(machine) => {
				machine.write(writer)
			}
			Self::FeedingTrough(trough) => trough.write(writer)?,
			Self::Hutch(hutch) => hutch.write(writer)?,
			Self::AnimalTrack(track) => track.write(writer)?,
			Self::WindowFrame { north } => writer.flag(*north),
		}
		Ok(())
	}
}

/// The moving-object classes (player, survivor, zombie, pushable, wheelie bin, giblets, thrown
/// bottle, vehicle, animal) and the dead body: none is ever in a square's object list (spec O3).
const CLASSES_NEVER_IN_A_SQUARE: [u8; 10] = [1, 2, 3, 4, 5, 11, 30, 31, 33, 36];

/// Reads the class id and the body that follows a serialise byte of 1.
fn read_serialised_body(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<ObjectBody> {
	let class_offset = reader.offset();
	let class = reader.u8()?;
	Ok(match class {
		CLASS_FLOOR_ITEM => ObjectBody::FloorItem(Box::new(FloorItem::read(reader, kinds)?)),
		CLASS_BARRICADE => ObjectBody::Barricade(Barricade::read(reader)?),
		_ => {
			if CLASSES_NEVER_IN_A_SQUARE.contains(&class) {
				let kind = SaveErrorKind::ClassNotInSquare(class);
				return Err(SaveError::at(class_offset, kind));
			}
			let common = CommonObject::read(reader, kinds)?;
			let kind = read_kind(reader, class, kinds).map_err(|error| match error.kind {
				SaveErrorKind::UnknownObjectClass(_) => SaveError::at(class_offset, error.kind),
				_ => error,
			})?;
			ObjectBody::Tile(Box::new(TileObject { common, kind }))
		}
	})
}

fn read_kind(reader: &mut Reader, class: u8, kinds: &dyn ItemKindSource) -> SaveResult<ObjectKind> {
	Ok(match class {
		CLASS_PLAIN => ObjectKind::Plain,
		CLASS_JUKEBOX => ObjectKind::Jukebox,
		CLASS_BROKEN_GLASS => ObjectKind::BrokenGlass,
		CLASS_CURTAIN => ObjectKind::Curtain(Curtain::read(reader)?),
		CLASS_RADIO => ObjectKind::Radio(read_optional_device(reader)?),
		CLASS_TELEVISION => ObjectKind::Television(read_optional_device(reader)?),
		CLASS_BARBECUE => ObjectKind::Barbecue(Barbecue::read(reader)?),
		CLASS_CLOTHES_DRYER => ObjectKind::ClothesDryer(Dryer::read(reader)?),
		CLASS_CLOTHES_WASHER => ObjectKind::ClothesWasher(Washer::read(reader)?),
		CLASS_FIREPLACE => ObjectKind::Fireplace(Fireplace::read_alone(reader)?),
		CLASS_STOVE => ObjectKind::Stove(Stove::read(reader)?),
		CLASS_DOOR => ObjectKind::Door(Door::read(reader)?),
		CLASS_PLAYER_BUILT => ObjectKind::PlayerBuilt(Box::new(PlayerBuilt::read(reader)?)),
		CLASS_TRAP => ObjectKind::Trap(Box::new(Trap::read(reader, kinds)?)),
		CLASS_BATTERY_CHARGER => {
			ObjectKind::BatteryCharger(Box::new(BatteryCharger::read(reader, kinds)?))
		}
		CLASS_GENERATOR => ObjectKind::Generator(Generator::read(reader)?),
		CLASS_COMPOST_BIN => ObjectKind::CompostBin(CompostBin::read(reader)?),
		CLASS_MANNEQUIN => ObjectKind::Mannequin(Box::new(Mannequin::read(reader, kinds)?)),
		CLASS_WINDOW => ObjectKind::Window(Window::read(reader)?),
		CLASS_TREE => ObjectKind::Tree(Tree {
			log_yield: reader.i8()?,
			damage_tenths: reader.i8()?,
		}),
		CLASS_LIGHT_SWITCH => ObjectKind::LightSwitch(LightSwitch::read(reader)?),
		CLASS_FIRE => ObjectKind::Fire(Fire::read(reader)?),
		CLASS_COMBINED_WASHER_DRYER => {
			ObjectKind::CombinedWasherDryer(WasherDryer::read(reader, true)?)
		}
		CLASS_STACKED_WASHER_DRYER => {
			ObjectKind::StackedWasherDryer(WasherDryer::read(reader, false)?)
		}
		CLASS_FEEDING_TROUGH => ObjectKind::FeedingTrough(FeedingTrough::read(reader)?),
		CLASS_HUTCH => ObjectKind::Hutch(Box::new(Hutch::read(reader, kinds)?)),
		CLASS_ANIMAL_TRACK => ObjectKind::AnimalTrack(AnimalTrack::read(reader)?),
		CLASS_BUTCHER_HOOK => ObjectKind::ButcherHook,
		CLASS_WINDOW_FRAME => ObjectKind::WindowFrame {
			north: reader.flag()?,
		},
		other => return Err(reader.error(SaveErrorKind::UnknownObjectClass(other))),
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::item::KindTable;

	fn read_object(bytes: &[u8]) -> SquareObject {
		let kinds = KindTable::default();
		let mut reader = Reader::new(bytes);
		let object = SquareObject::read(&mut reader, &kinds).unwrap();
		reader.expect_end().unwrap();
		let mut writer = Writer::new();
		object.write(&mut writer).unwrap();
		assert_eq!(writer.as_bytes(), bytes);
		object
	}

	#[test]
	fn plain_tile_object() {
		// list flags 0, serialise 1, class 0, sprite 5, header 0
		let object = read_object(&[0, 1, 0, 0, 0, 0, 5, 0]);
		assert!(
			matches!(object.body, ObjectBody::Tile(ref tile) if tile.kind == ObjectKind::Plain)
		);
	}

	#[test]
	fn list_membership_bits_are_kept() {
		let object = read_object(&[6, 1, 0, 0, 0, 0, 5, 0]);
		assert!(object.in_special_list && object.in_world_item_list);
	}

	#[test]
	fn tree_has_two_signed_bytes() {
		let object = read_object(&[0, 1, 28, 0, 0, 0, 9, 0, 3, 0xFF]);
		let ObjectBody::Tile(tile) = object.body else {
			panic!("tree is a tile object")
		};
		assert_eq!(
			tile.kind,
			ObjectKind::Tree(Tree {
				log_yield: 3,
				damage_tenths: -1
			})
		);
	}

	#[test]
	fn window_frame_class_41() {
		read_object(&[0, 1, 41, 0, 0, 0, 9, 0, 1]);
	}

	#[test]
	fn an_unused_class_id_names_the_class_and_its_offset() {
		let kinds = KindTable::default();
		let error =
			SquareObject::read(&mut Reader::new(&[0, 1, 25, 0, 0, 0, 9, 0]), &kinds).unwrap_err();
		assert_eq!(error.kind, SaveErrorKind::UnknownObjectClass(25));
		assert_eq!(error.offset, 2);
	}

	#[test]
	fn moving_object_classes_never_occur_in_a_square() {
		let kinds = KindTable::default();
		for class in CLASSES_NEVER_IN_A_SQUARE {
			let bytes = [0, 1, class, 0, 0, 0, 9, 0];
			let error = SquareObject::read(&mut Reader::new(&bytes), &kinds).unwrap_err();
			assert_eq!(error.kind, SaveErrorKind::ClassNotInSquare(class));
			assert_eq!(error.offset, 2);
		}
	}

	#[test]
	fn an_object_that_does_not_serialise_is_two_bytes_and_is_kept() {
		let object = read_object(&[2, 0]);
		assert!(object.in_special_list && !object.in_world_item_list);
		assert_eq!(object.body, ObjectBody::NotSaved);
	}

	#[test]
	fn butcher_hook_is_the_common_part_only() {
		let object = read_object(&[0, 1, 40, 0, 0, 0, 9, 0]);
		let ObjectBody::Tile(tile) = object.body else {
			panic!("a butcher hook is a tile object")
		};
		assert_eq!(tile.kind, ObjectKind::ButcherHook);
	}

	#[test]
	fn combined_washer_dryer_starts_with_the_active_half() {
		let mut bytes = vec![0, 1, 34, 0, 0, 0, 9, 0, 1, 0];
		bytes.extend_from_slice(&0.5f32.to_be_bytes());
		bytes.push(1);
		read_object(&bytes);
	}

	#[test]
	fn player_built_flag_word_selects_fields() {
		// flag word: open (1) + health (16) + thumpable (1<<24)
		let word: i64 = 1 | 16 | (1 << 24);
		let mut bytes = vec![0, 1, 18, 0, 0, 0, 9, 0];
		bytes.extend_from_slice(&word.to_be_bytes());
		bytes.extend_from_slice(&250i32.to_be_bytes());
		let object = read_object(&bytes);
		let ObjectBody::Tile(tile) = object.body else {
			panic!("player-built is a tile object")
		};
		let ObjectKind::PlayerBuilt(built) = tile.kind else {
			panic!("expected player-built")
		};
		assert_eq!(built.health, Some(250));
		assert!(
			built.traits.has(PlayerBuiltTraits::OPEN)
				&& built.traits.has(PlayerBuiltTraits::THUMPABLE)
		);
	}
}
