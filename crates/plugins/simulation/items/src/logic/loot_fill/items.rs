//! What a fill needs to know about the item a list entry names (spec: sim/loot-decay.md L5, L9, L11, L16): whether the item exists, what text makes
//! it, what it weighs for the room test, the multiplier of its loot kind, and the properties that change its chance.

use pz_data_items::items::{ItemCatalog, ItemScript};

use super::options::LootOptions;
use super::state::GunProfile;
use crate::logic::environment::has_fluid_container;
use crate::logic::loot::{ignores_zombie_density, loot_type};
use crate::logic::script_values::script_weight;

/// The tag of items that are more likely in a world with no zombies (L5).
const MORE_WHEN_NO_ZOMBIES_TAG: &str = "base:morewhennozombies";
/// The script key that gives the number of items a spawn counts for (the dump weighs a spawn as weight x count).
/// The script type of weapons.
const WEAPON_TYPE: &str = "base:weapon";
const COUNT_KEY: &str = "count";
/// The script key of the item a spawn brings along (L16).
const SPAWN_WITH_KEY: &str = "spawnwith";
/// L5: a list name that ends like this spawns the item without the ending when that item holds a fluid.
const EMPTY_SUFFIX: &str = "Empty";

/// The tag of the loose rounds items.
const AMMUNITION_TAG: &str = "base:ammo";
/// The script keys of a firearm: what it shoots, the magazine it takes and the box of rounds that fits it.
const AMMO_TYPE_KEY: &str = "ammotype";
const MAGAZINE_TYPE_KEY: &str = "magazinetype";
const AMMO_BOX_KEY: &str = "ammobox";
const MAX_AMMO_KEY: &str = "maxammo";
/// The module prefix of an ammunition type's name.
const AMMO_TYPE_PREFIX: &str = "base:";

/// The firearm of a list entry and the spare ammunition items that come with it (spec: loot-spawning LT18).
#[derive(Debug, Clone, PartialEq)]
pub struct GunLoot {
	pub profile: GunProfile,
	/// The magazine item the gun takes and the rounds it holds when full.
	pub magazine: Option<(String, i32)>,
	pub ammo_box: Option<String>,
	/// The item of loose rounds.
	pub loose_rounds: Option<String>,
}

/// A list entry's item.
#[derive(Debug, Clone, PartialEq)]
pub struct LootItem {
	/// The text the item is made from: its full type, or the entry's own name for the empty variant of a fluid container.
	pub create_text: String,
	/// The item's type without its module, for the bag lists of L18.
	pub type_name: String,
	/// What the room test counts: the script weight times the count.
	pub weight: f32,
	/// L9, L11: the multiplier of the item's loot kind, 0 when the removal list names it.
	pub multiplier: f32,
	/// L5: the item doubles in a world with no zombies.
	pub more_when_no_zombies: bool,
	/// L12: the item gets no density term.
	pub ignores_density: bool,
	/// L16: the item the script says comes with this one.
	pub companion: Option<String>,
	/// LT18: the spare ammunition a firearm brings.
	pub gun: Option<GunLoot>,
}

/// The items a list can name.
pub trait LootItems {
	/// The item a list entry names, or `None` for a name that is no item (L5: the entry is dropped).
	fn resolve(
		&self,
		name: &str,
		options: &LootOptions,
	) -> Option<LootItem>;
}

/// The items of an item catalog.
pub struct CatalogItems<'a> {
	pub catalog: &'a ItemCatalog,
}

impl LootItems for CatalogItems<'_> {
	fn resolve(
		&self,
		name: &str,
		options: &LootOptions,
	) -> Option<LootItem> {
		if let Some(script) = self.catalog.get(name) {
			return Some(describe(script, script.full_type(), name, options, self.catalog));
		}
		let base = name.strip_suffix(EMPTY_SUFFIX)?;
		let script = self.catalog.get(base).filter(|script| has_fluid_container(script))?;
		Some(describe(script, name.to_owned(), name, options, self.catalog))
	}
}

fn describe(
	script: &ItemScript,
	create_text: String,
	name_as_written: &str,
	options: &LootOptions,
	catalog: &ItemCatalog,
) -> LootItem {
	let count = script.key_integer(COUNT_KEY).unwrap_or(1).max(1);
	LootItem {
		create_text,
		type_name: script.name().to_owned(),
		weight: script_weight(script) * count as f32,
		multiplier: multiplier_of(script, name_as_written, options),
		more_when_no_zombies: script.has_tag(MORE_WHEN_NO_ZOMBIES_TAG),
		ignores_density: ignores_zombie_density(script),
		companion: script.key_text(SPAWN_WITH_KEY).map(str::to_owned),
		gun: gun_loot(script, catalog),
	}
}

/// LT18: a script that names what it shoots is a firearm; its spares are the items its script names, and the loose rounds of its ammunition type.
fn gun_loot(
	script: &ItemScript,
	catalog: &ItemCatalog,
) -> Option<GunLoot> {
	let ammo_type = script.key_text(AMMO_TYPE_KEY)?;
	if !script.is_type(WEAPON_TYPE) {
		return None;
	}
	let magazine = script.key_text(MAGAZINE_TYPE_KEY);
	Some(GunLoot {
		profile: GunProfile {
			max_ammo: script.key_integer(MAX_AMMO_KEY).unwrap_or(0),
			takes_magazine: magazine.is_some(),
		},
		magazine: magazine.and_then(|name| {
			let item = catalog.get(name)?;
			Some((item.full_type(), item.key_integer(MAX_AMMO_KEY).unwrap_or(0)))
		}),
		ammo_box: script
			.key_text(AMMO_BOX_KEY)
			.and_then(|name| catalog.get(name))
			.map(ItemScript::full_type),
		loose_rounds: loose_rounds_of(ammo_type, catalog),
	})
}

// pzr:dev D522 the item of loose rounds for an ammunition type is found by its name, and the spares of a firearm are made with no room test
/// The item of loose rounds for an ammunition type such as `base:bullets_9mm`: the item tagged as ammunition whose name is the words of the type
/// joined, in order or with the calibre first (`Bullets9mm`, `556Bullets`).
fn loose_rounds_of(
	ammo_type: &str,
	catalog: &ItemCatalog,
) -> Option<String> {
	let words: Vec<&str> =
		ammo_type.strip_prefix(AMMO_TYPE_PREFIX).unwrap_or(ammo_type).split('_').collect();
	let in_order = words.concat();
	let calibre_first = words.iter().rev().copied().collect::<Vec<_>>().concat();
	catalog
		.all()
		.iter()
		.find(|item| {
			let name = item.name().to_ascii_lowercase();
			item.has_tag(AMMUNITION_TAG) && (name == in_order || name == calibre_first)
		})
		.map(ItemScript::full_type)
}

/// L9, L11: the multiplier of the item's loot kind, or 0 for an item the removal list names.
fn multiplier_of(
	script: &ItemScript,
	name_as_written: &str,
	options: &LootOptions,
) -> f32 {
	if options.removes(name_as_written) {
		return 0.0;
	}
	options.kinds.of(loot_type(script))
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::test_support::one;

	const SCRIPTS: &str = "module Base {
		item Bullets9mm { ItemType = base:normal, Tags = base:ammo, }
		item 556Bullets { ItemType = base:normal, Tags = base:ammo, }
		item Bullets9mmBox { ItemType = base:normal, }
		item 9mmClip { ItemType = base:normal, MaxAmmo = 15, }
		item Pistol { ItemType = base:weapon, AmmoType = base:bullets_9mm, MagazineType = Base.9mmClip, AmmoBox = Base.Bullets9mmBox, MaxAmmo = 15, }
		item Rifle { ItemType = base:weapon, AmmoType = base:bullets_556, MaxAmmo = 30, }
	}";

	#[test]
	fn the_loose_rounds_of_an_ammunition_type_are_the_ammunition_item_named_by_its_words() {
		let catalog = one(SCRIPTS).catalog;
		assert_eq!(
			loose_rounds_of("base:bullets_9mm", &catalog).as_deref(),
			Some("Base.Bullets9mm")
		);
		assert_eq!(
			loose_rounds_of("base:bullets_556", &catalog).as_deref(),
			Some("Base.556Bullets")
		);
		assert_eq!(loose_rounds_of("base:bullets_44", &catalog), None);
	}

	#[test]
	fn a_firearm_names_its_magazine_box_and_loose_rounds_and_a_plain_item_names_none() {
		let catalog = one(SCRIPTS).catalog;
		let pistol =
			gun_loot(catalog.get("Pistol").expect("defined"), &catalog).expect("a firearm");
		assert!(pistol.profile.takes_magazine);
		assert_eq!(pistol.magazine, Some(("Base.9mmClip".to_owned(), 15)));
		assert_eq!(pistol.ammo_box.as_deref(), Some("Base.Bullets9mmBox"));
		let rifle = gun_loot(catalog.get("Rifle").expect("defined"), &catalog).expect("a firearm");
		assert!(!rifle.profile.takes_magazine && rifle.magazine.is_none());
		assert!(gun_loot(catalog.get("Bullets9mm").expect("defined"), &catalog).is_none());
	}
}
