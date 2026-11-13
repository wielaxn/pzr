//! The kind an item is, by the `ItemType` of its script: which members its object has and what `getCategory` says
//! (spec: sim/inventory-engine.md SU4, measured on all 5,092 scripts of the build).

use pz_data_items::items::ItemScript;

const FOOD_TYPE: &str = "base:food";
const DRAINABLE_TYPE: &str = "base:drainable";
const WEAPON_TYPE: &str = "base:weapon";
const CLOTHING_TYPE: &str = "base:clothing";
const CONTAINER_TYPE: &str = "base:container";
const LITERATURE_TYPE: &str = "base:literature";
const KEY_TYPE: &str = "base:key";
const WEAPON_PART_TYPE: &str = "base:weaponpart";
const MAP_TYPE: &str = "base:map";
const ALARM_CLOCK_TYPE: &str = "base:alarmclock";
const ALARM_CLOCK_CLOTHING_TYPE: &str = "base:alarmclockclothing";
const RADIO_TYPE: &str = "base:radio";
const MOVEABLE_TYPE: &str = "base:moveable";
const ANIMAL_TYPE: &str = "base:animal";

/// The kind of an item. A script without a known `ItemType` makes a plain item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemClass {
	/// A plain item with no members of its own.
	Plain,
	Food,
	Drainable,
	Weapon,
	Clothing,
	Container,
	Literature,
	Key,
	WeaponPart,
	Map,
	AlarmClock,
	AlarmClockClothing,
	Radio,
	Moveable,
	Animal,
}

/// Every script type with the kind it makes.
const KINDS_BY_ITEM_TYPE: [(&str, ItemClass); 14] = [
	(FOOD_TYPE, ItemClass::Food),
	(DRAINABLE_TYPE, ItemClass::Drainable),
	(WEAPON_TYPE, ItemClass::Weapon),
	(CLOTHING_TYPE, ItemClass::Clothing),
	(CONTAINER_TYPE, ItemClass::Container),
	(LITERATURE_TYPE, ItemClass::Literature),
	(KEY_TYPE, ItemClass::Key),
	(WEAPON_PART_TYPE, ItemClass::WeaponPart),
	(MAP_TYPE, ItemClass::Map),
	(ALARM_CLOCK_TYPE, ItemClass::AlarmClock),
	(ALARM_CLOCK_CLOTHING_TYPE, ItemClass::AlarmClockClothing),
	(RADIO_TYPE, ItemClass::Radio),
	(MOVEABLE_TYPE, ItemClass::Moveable),
	(ANIMAL_TYPE, ItemClass::Animal),
];

/// What `getCategory` says of a kind that has no category of its own.
const PLAIN_CATEGORY: &str = "Item";

impl ItemClass {
	/// The kind the script's `ItemType` makes.
	pub fn of(script: &ItemScript) -> ItemClass {
		KINDS_BY_ITEM_TYPE
			.iter()
			.find(|(item_type, _)| script.is_type(item_type))
			.map_or(ItemClass::Plain, |&(_, class)| class)
	}

	/// The script type a `Type:` text names (CO7: `Food`, `Weapon` and `AlarmClock` are measured; the others follow the same spelling, one name
	/// for each kind, `Normal` for a plain item: not measured).
	pub fn script_type_name(self) -> &'static str {
		match self {
			ItemClass::Plain => "Normal",
			ItemClass::Food => "Food",
			ItemClass::Drainable => "Drainable",
			ItemClass::Weapon => "Weapon",
			ItemClass::Clothing => "Clothing",
			ItemClass::Container => "Container",
			ItemClass::Literature => "Literature",
			ItemClass::Key => "Key",
			ItemClass::WeaponPart => "WeaponPart",
			ItemClass::Map => "Map",
			ItemClass::AlarmClock => "AlarmClock",
			ItemClass::AlarmClockClothing => "AlarmClockClothing",
			ItemClass::Radio => "Radio",
			ItemClass::Moveable => "Moveable",
			ItemClass::Animal => "Animal",
		}
	}

	/// `getCategory`: the kind's name. Plain items, drainables, maps, radios and moveables are all `Item` (measured counts of `new.all`);
	/// the two alarm-clock kinds are `AlarmClock`.
	pub fn category_name(self) -> &'static str {
		match self {
			ItemClass::Food => "Food",
			ItemClass::Weapon => "Weapon",
			ItemClass::Clothing => "Clothing",
			ItemClass::Container => "Container",
			ItemClass::Literature => "Literature",
			ItemClass::Key => "Key",
			ItemClass::WeaponPart => "WeaponPart",
			ItemClass::AlarmClock | ItemClass::AlarmClockClothing => "AlarmClock",
			ItemClass::Animal => "Animal",
			ItemClass::Plain
			| ItemClass::Drainable
			| ItemClass::Map
			| ItemClass::Radio
			| ItemClass::Moveable => PLAIN_CATEGORY,
		}
	}
}
