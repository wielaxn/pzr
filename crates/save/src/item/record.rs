//! One item and the containers of items (spec save.items.record.001, I1 to I4; container I13).

use crate::error::{SaveError, SaveErrorKind, SaveResult};
use crate::item::device::DeviceRecord;
use crate::item::food::Food;
use crate::item::gear::{AlarmClock, Clothing, KeyData, Literature, Moveable};
use crate::item::options::ItemOptions;
use crate::item::visual::ItemVisual;
use crate::item::weapon::Weapon;
use crate::item::{ItemKind, ItemKindSource, read_optional_device, write_optional_device};
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, count_i32, count_u16, flag_word};

const HAS_USE_COUNT: u64 = 1;
const HAS_CONDITION: u64 = 1 << 2;
const HAS_VISUAL: u64 = 1 << 3;
const HAS_COLOUR: u64 = 1 << 4;
const HAS_ITEM_CAPACITY: u64 = 1 << 5;
const HAS_OPTIONS: u64 = 1 << 6;
/// Bit 2 is reserved and carries no data; the stock writer never sets it.
const HEADER_BITS: u64 =
	HAS_USE_COUNT | HAS_CONDITION | HAS_VISUAL | HAS_COLOUR | HAS_ITEM_CAPACITY | HAS_OPTIONS;

/// A bag's own state: ids, weight reduction and the contents.
#[derive(Debug, Clone, PartialEq)]
pub struct BagContents {
	/// The id of the inner container.
	pub container_id: i32,
	/// Weight reduction.
	pub weight_reduction: i32,
	/// The items inside.
	pub contents: Container,
}

/// The kind-specific part of an item.
#[derive(Debug, Clone, PartialEq)]
pub enum ItemKindData {
	/// No extras.
	Plain,
	/// Food.
	Food(Food),
	/// Clothing.
	Clothing(Clothing),
	/// A clock worn as clothing.
	AlarmClockClothing(Clothing, AlarmClock),
	/// A weapon.
	Weapon(Weapon),
	/// A bag.
	Container(BagContents),
	/// A book, magazine or note.
	Literature(Literature),
	/// A key.
	Key(KeyData),
	/// Furniture.
	Moveable(Moveable),
	/// A radio item: furniture fields and the device.
	Radio(Moveable, Option<DeviceRecord>),
	/// An alarm clock.
	AlarmClock(AlarmClock),
	/// Extras that are not specified, kept as the bytes found after the common part.
	Opaque(Vec<u8>),
}

/// An inventory item: identity, the properties that differ from the script, and its kind's extras.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
	/// Registry id of the item type (from the world dictionary).
	pub registry_id: i16,
	/// The save type, always -1 in this build.
	pub save_type: i8,
	/// The item's own id.
	pub id: i32,
	/// The use count, if it differs from 1.
	pub use_count: Option<i32>,
	/// The condition, if it differs from the maximum.
	pub condition: Option<i8>,
	/// The clothing look.
	pub visual: Option<ItemVisual>,
	/// A colour (red, green, blue, alpha).
	pub colour: Option<[u8; 4]>,
	/// The item capacity.
	pub item_capacity: Option<f32>,
	/// The optional properties behind the second-level word.
	pub options: ItemOptions,
	/// The kind's extras.
	pub kind_data: ItemKindData,
}

impl Item {
	/// Reads an item that fills `reader` (the item inside a size prefix).
	pub fn read_sized(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let item = Self::read_body(reader, kinds, true)?;
		reader.expect_end()?;
		Ok(item)
	}

	/// Reads an item that has no size prefix (a weapon attachment): the next field starts where it ends.
	pub fn read_unsized(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		Self::read_body(reader, kinds, false)
	}

	fn read_body(reader: &mut Reader, kinds: &dyn ItemKindSource, sized: bool) -> SaveResult<Self> {
		let registry_id = reader.i16()?;
		let save_type = reader.i8()?;
		let id = reader.i32()?;
		let header = reader.u8()? as u64;
		reader.check_flags("item header", header, HEADER_BITS)?;
		let has = |bit: u64| header & bit != 0;
		let use_count = read_when(has(HAS_USE_COUNT), || reader.i32())?;
		let condition = read_when(has(HAS_CONDITION), || reader.i8())?;
		let visual = read_when(has(HAS_VISUAL), || ItemVisual::read(reader))?;
		let colour = read_when(has(HAS_COLOUR), || reader.byte_array())?;
		let item_capacity = read_when(has(HAS_ITEM_CAPACITY), || reader.f32())?;
		let options = match has(HAS_OPTIONS) {
			true => {
				let word = reader.u32()?;
				ItemOptions::read(reader, word)?
			}
			false => ItemOptions::default(),
		};
		let kind = kinds
			.kind_of(registry_id)
			.ok_or_else(|| reader.error(SaveErrorKind::UnknownItemKind { registry_id }))?;
		let kind_data = ItemKindData::read(reader, kind, kinds, sized)?;
		Ok(Self {
			registry_id,
			save_type,
			id,
			use_count,
			condition,
			visual,
			colour,
			item_capacity,
			options,
			kind_data,
		})
	}

	/// Writes the item without a size prefix.
	pub fn write_unsized(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.i16(self.registry_id);
		writer.i8(self.save_type);
		writer.i32(self.id);
		let options_word = self.options.word();
		writer.u8(flag_word(&[
			(HAS_USE_COUNT, self.use_count.is_some()),
			(HAS_CONDITION, self.condition.is_some()),
			(HAS_VISUAL, self.visual.is_some()),
			(HAS_COLOUR, self.colour.is_some()),
			(HAS_ITEM_CAPACITY, self.item_capacity.is_some()),
			(HAS_OPTIONS, options_word != 0),
		]) as u8);
		if let Some(uses) = self.use_count {
			writer.i32(uses);
		}
		if let Some(condition) = self.condition {
			writer.i8(condition);
		}
		if let Some(visual) = &self.visual {
			visual.write(writer)?;
		}
		if let Some(colour) = self.colour {
			writer.bytes(&colour);
		}
		if let Some(capacity) = self.item_capacity {
			writer.f32(capacity);
		}
		if options_word != 0 {
			writer.u32(options_word);
			self.options.write(writer)?;
		}
		self.kind_data.write(writer)
	}
}

impl ItemKindData {
	fn read(
		reader: &mut Reader,
		kind: ItemKind,
		kinds: &dyn ItemKindSource,
		sized: bool,
	) -> SaveResult<Self> {
		Ok(match kind {
			ItemKind::Plain => Self::Plain,
			ItemKind::Food => Self::Food(Food::read(reader)?),
			ItemKind::Clothing => Self::Clothing(Clothing::read(reader)?),
			ItemKind::AlarmClockClothing => {
				Self::AlarmClockClothing(Clothing::read(reader)?, AlarmClock::read(reader)?)
			}
			ItemKind::Weapon => Self::Weapon(Weapon::read(reader, kinds)?),
			ItemKind::Container => Self::Container(BagContents {
				container_id: reader.i32()?,
				weight_reduction: reader.i32()?,
				contents: Container::read(reader, kinds)?,
			}),
			ItemKind::Literature => Self::Literature(Literature::read(reader)?),
			ItemKind::Key => Self::Key(KeyData::read(reader)?),
			ItemKind::Moveable => Self::Moveable(Moveable::read(reader)?),
			ItemKind::Radio => {
				let moveable = Moveable::read(reader)?;
				Self::Radio(moveable, read_optional_device(reader)?)
			}
			ItemKind::AlarmClock => Self::AlarmClock(AlarmClock::read(reader)?),
			ItemKind::Opaque if sized => Self::Opaque(reader.rest().to_vec()),
			ItemKind::Opaque => {
				return Err(reader.error(SaveErrorKind::Unsupported(
					"unsized item with unspecified extras",
				)));
			}
		})
	}

	fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		match self {
			Self::Plain => Ok(()),
			Self::Food(food) => food.write(writer),
			Self::Clothing(clothing) => clothing.write(writer),
			Self::AlarmClockClothing(clothing, clock) => {
				clothing.write(writer)?;
				clock.write(writer);
				Ok(())
			}
			Self::Weapon(weapon) => weapon.write(writer),
			Self::Container(bag) => {
				writer.i32(bag.container_id);
				writer.i32(bag.weight_reduction);
				bag.contents.write(writer)
			}
			Self::Literature(literature) => literature.write(writer),
			Self::Key(key) => {
				key.write(writer);
				Ok(())
			}
			Self::Moveable(moveable) => moveable.write(writer),
			Self::Radio(moveable, device) => {
				moveable.write(writer)?;
				write_optional_device(writer, device)
			}
			Self::AlarmClock(clock) => {
				clock.write(writer);
				Ok(())
			}
			Self::Opaque(bytes) => {
				writer.bytes(bytes);
				Ok(())
			}
		}
	}
}

/// A size-prefixed item that was decoded, or its bytes when it could not be (unknown registry id,
/// an unspecified part): keeping the bytes makes the re-encoded file identical (spec V3).
#[derive(Debug, Clone, PartialEq)]
pub enum ItemOrRaw {
	/// A decoded item.
	Item(Box<Item>),
	/// The item body as found.
	Raw(Vec<u8>),
}

impl ItemOrRaw {
	/// Reads i32 length and body. A body this crate cannot decode is kept as bytes.
	pub fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let mut body = reader.sized_block()?;
		let mut attempt = body.clone();
		match Item::read_sized(&mut attempt, kinds) {
			Ok(item) => Ok(Self::Item(Box::new(item))),
			Err(error) if keeps_raw(&error) => Ok(Self::Raw(body.rest().to_vec())),
			Err(error) => Err(error),
		}
	}

	/// Writes i32 length and body.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.sized_block(|w| match self {
			Self::Item(item) => item.write_unsized(w),
			Self::Raw(bytes) => {
				w.bytes(bytes);
				Ok(())
			}
		})
	}
}

fn keeps_raw(error: &SaveError) -> bool {
	matches!(
		error.kind,
		SaveErrorKind::Unsupported(_)
			| SaveErrorKind::UnlistedFlag { .. }
			| SaveErrorKind::UnknownItemKind { .. }
			| SaveErrorKind::TrailingBytes(_)
	)
}

/// Identical items stored once: the first item's body and the ids of the others.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemGroup {
	/// The first item of the group.
	pub first: ItemOrRaw,
	/// The ids of the second to last item (all identical to the first in everything but the id).
	pub other_ids: Vec<i32>,
}

/// A container record: type name, explored flag, item groups, looted flag and capacity.
#[derive(Debug, Clone, PartialEq)]
pub struct Container {
	/// The container's name ("crate", "fridge", "inventorymale", "floor", ...).
	pub container_type: SaveString,
	/// The loot for this container has been generated.
	pub explored: bool,
	/// Item groups in file order (grouped by item type, see spec I13).
	pub groups: Vec<ItemGroup>,
	/// The container has been looted.
	pub looted: bool,
	/// Capacity.
	pub capacity: i32,
}

impl Container {
	/// Reads a container record.
	pub fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let container_type = reader.text()?;
		let explored = reader.flag()?;
		let group_count = reader.u16()? as usize;
		let groups = reader.list(group_count, |r| ItemGroup::read(r, kinds))?;
		Ok(Self {
			container_type,
			explored,
			groups,
			looted: reader.flag()?,
			capacity: reader.i32()?,
		})
	}

	/// Writes a container record.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.text(&self.container_type)?;
		writer.flag(self.explored);
		writer.u16(count_u16(self.groups.len(), "item groups")?);
		for group in &self.groups {
			group.write(writer)?;
		}
		writer.flag(self.looted);
		writer.i32(self.capacity);
		Ok(())
	}
}

impl ItemGroup {
	/// Reads one group: i32 count, the first item, then count - 1 ids.
	pub fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let count = reader.i32()?;
		if count < 1 {
			return Err(reader.error(SaveErrorKind::Invalid("item group count below 1")));
		}
		let first = ItemOrRaw::read(reader, kinds)?;
		let other_ids = reader.list(count as usize - 1, |r| r.i32())?;
		Ok(Self { first, other_ids })
	}

	/// Writes one group.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.i32(count_i32(self.other_ids.len() + 1, "items in a group")?);
		self.first.write(writer)?;
		self.other_ids.iter().for_each(|&id| writer.i32(id));
		Ok(())
	}
}
