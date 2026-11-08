//! Item records: an inventory item as the game stores it, and the containers that hold items
//! (spec save.items.record.001, save.items.container.001).

mod device;
mod food;
mod gear;
mod options;
mod record;
mod visual;
mod weapon;

pub use device::{DeviceRecord, LightFixture, RadioPreset, RadioPresets};
pub use food::{Food, Milk, Nutrition};
pub use gear::{
	AlarmClock, Clothing, ClothingPatch, KeyData, Literature, Moveable, PageCountWidth,
};
pub use options::{ItemOptions, RemoteControl};
pub use record::{BagContents, Container, Item, ItemGroup, ItemKindData, ItemOrRaw};
pub use visual::ItemVisual;
pub use weapon::Weapon;

pub(crate) use device::{read_optional_device, write_optional_device};

use std::collections::HashMap;

/// Which extras an item has after the common part. It follows the item script's type one to one
/// (spec save.items.record.001, I5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemKind {
	/// Normal, drainable and weapon-part items: no extras.
	Plain,
	/// Food.
	Food,
	/// Clothing.
	Clothing,
	/// A clock worn as clothing.
	AlarmClockClothing,
	/// A weapon.
	Weapon,
	/// A bag that holds items.
	Container,
	/// A book, magazine or note.
	Literature,
	/// A key.
	Key,
	/// Furniture that can be picked up.
	Moveable,
	/// A radio item.
	Radio,
	/// An alarm clock.
	AlarmClock,
	/// Maps and animals: the extras are not specified and are kept as bytes.
	Opaque,
}

impl ItemKind {
	/// The kind for an item script's type name (case does not matter), or `None` if unknown.
	pub fn from_script_type(name: &str) -> Option<Self> {
		match name.to_ascii_lowercase().as_str() {
			"normal" | "drainable" | "weaponpart" => Some(Self::Plain),
			"food" => Some(Self::Food),
			"clothing" => Some(Self::Clothing),
			"alarmclockclothing" => Some(Self::AlarmClockClothing),
			"weapon" => Some(Self::Weapon),
			"container" => Some(Self::Container),
			"literature" => Some(Self::Literature),
			"key" => Some(Self::Key),
			"moveable" => Some(Self::Moveable),
			"radio" => Some(Self::Radio),
			"alarmclock" => Some(Self::AlarmClock),
			"map" | "animal" => Some(Self::Opaque),
			_ => None,
		}
	}
}

/// Tells the reader which kind an item registry id has. The save file does not say; the item
/// scripts do (spec save.items.record.001, "Inputs").
pub trait ItemKindSource {
	/// The kind of the item type with this registry id, if known.
	fn kind_of(&self, registry_id: i16) -> Option<ItemKind>;
}

/// A plain table from registry id to kind.
#[derive(Debug, Clone, Default)]
pub struct KindTable {
	kinds: HashMap<i16, ItemKind>,
}

impl KindTable {
	/// Records the kind of one registry id.
	pub fn insert(&mut self, registry_id: i16, kind: ItemKind) {
		self.kinds.insert(registry_id, kind);
	}

	/// How many registry ids are known.
	pub fn len(&self) -> usize {
		self.kinds.len()
	}

	/// True when no registry id is known.
	pub fn is_empty(&self) -> bool {
		self.kinds.is_empty()
	}
}

impl ItemKindSource for KindTable {
	fn kind_of(&self, registry_id: i16) -> Option<ItemKind> {
		self.kinds.get(&registry_id).copied()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn script_types_map_to_kinds_ignoring_case() {
		assert_eq!(ItemKind::from_script_type("Food"), Some(ItemKind::Food));
		assert_eq!(
			ItemKind::from_script_type("weaponpart"),
			Some(ItemKind::Plain)
		);
		assert_eq!(
			ItemKind::from_script_type("AlarmClockClothing"),
			Some(ItemKind::AlarmClockClothing)
		);
		assert_eq!(ItemKind::from_script_type("map"), Some(ItemKind::Opaque));
		assert_eq!(ItemKind::from_script_type("nonsense"), None);
	}
}
