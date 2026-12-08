//! The loaded item and fluid data a game needs to make items: the item catalog and the fluid book.
//!
//! The simulation holds one of these and makes items from it by full type name (`Base.Axe`), so it never has to
//! name the data crate's types itself.

use std::path::Path;

use pz_data::script::script_sources;
use pz_data::tables::{ITEM_NAME_TABLE_PATH, ItemNameTable};
use pz_data_appearance::{AppearanceData, AppearanceSource, DiskFolder};
use pz_data_items::item_world::load_item_world;
use pz_data_items::items::ItemCatalog;
use pz_data_tiles::{SpriteTable, load_sprite_table, read_entity_sprites, stock_tile_files};

use pz_data_items::items::{ComponentKind, ItemScript};

use crate::logic::clothing_looks::ClothingLooks;
use crate::logic::fluids::{FluidBook, fill_new_item};
use crate::logic::inventory::{ItemId, ItemStore};
use crate::logic::weapon::WeaponScript;
use crate::logic::moveable_weight::{keep_moveable_item_sprites, moveable_instance_weight};

/// CR1: the module a type text without a module is looked up in.
const DEFAULT_MODULE: &str = "Base";
/// CR1: the module of the text that makes a moveable.
const MOVEABLE_MODULE: &str = "Moveables";
/// CR1: the full type of the script every `Moveables.Moveable` text makes.
const MOVEABLE_FULL_TYPE: &str = "Base.Moveable";
/// CR2: the ending of a type text that names an empty fluid container.
const EMPTY_SUFFIX: &str = "Empty";

/// Whether a type text may name an item by the Empty suffix (CR2): `instanceItem` allows it, `AddItem(text)` does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptySuffix {
	Allowed,
	NotAllowed,
}

/// What a type text names: the script, and whether the item is made empty.
struct NamedScript<'a> {
	script: &'a ItemScript,
	emptied: bool,
}

/// An item made from a type text whose creation function has not run yet.
#[derive(Debug, Clone, Copy)]
pub struct StartedItem {
	/// The new item.
	pub item: ItemId,
	emptied: bool,
}

/// Every item script and fluid of the game and its mods.
pub struct ItemEnvironment {
	/// The item scripts by full type name.
	pub catalog: ItemCatalog,
	/// The fluids and their rules.
	pub fluids: FluidBook,
	/// What each clothing file says about the look of a new item (tint, textures).
	pub clothing: ClothingLooks,
	/// The world sprites the moveable items name, whose pick-up weight is the weight of a new moveable item (D22).
	pub sprites: SpriteTable,
	/// The English item names: a moveable item with no name of its own weighs nothing (D22, N3).
	pub item_names: ItemNameTable,
}

impl ItemEnvironment {
	/// Reads the base game's scripts from an install folder. Mods are not read here.
	pub fn load_install(install: &Path) -> Result<ItemEnvironment, String> {
		let loaded = load_item_world(&script_sources(install, &[])).map_err(|e| e.to_string())?;
		let appearance =
			AppearanceData::load(&[AppearanceSource::base_game(DiskFolder::new(install))]);
		let sprites = keep_moveable_item_sprites(read_sprites(install)?, &loaded.items.catalog);
		Ok(ItemEnvironment {
			catalog: loaded.items.catalog,
			fluids: FluidBook::from_catalog(&loaded.fluids),
			clothing: ClothingLooks::from_appearance(&appearance),
			sprites,
			item_names: read_item_names(install),
		})
	}

	/// The weapon numbers of the script a full type names (`Base.BareHands`), or `None` when there is no such script or it is not a weapon.
	pub fn weapon_script(
		&self,
		full_type: &str,
	) -> Option<WeaponScript> {
		WeaponScript::from_script(self.catalog.get(full_type)?)
	}

	/// Whether the item's display name is its own: a name in the table, or the script's display name key, rather than the full type (N3).
	fn has_own_display_name(
		&self,
		script: &ItemScript,
	) -> bool {
		let full_type = script.full_type();
		self.item_names.display_name(&full_type, script.display_name_key()) != full_type
	}

	/// Makes a new item of the given full type (`Base.Axe`) in `store`, outside every container. The item holds the fluid
	/// its script starts it with (CR4).
	pub fn make_item(
		&self,
		store: &mut ItemStore,
		full_type: &str,
	) -> Result<ItemId, String> {
		let script = self.catalog.get(full_type).ok_or_else(|| format!("no item {full_type}"))?;
		Ok(self.make_from_script(store, script))
	}

	/// CR1, CR2: makes the item a type text names, or nothing for a text that names none, and finishes it at once (no creation function
	/// runs between the two steps of [`ItemEnvironment::start_item_from_text`] and [`ItemEnvironment::finish_new_item`]).
	pub fn make_item_from_text(
		&self,
		store: &mut ItemStore,
		text: &str,
		empty_suffix: EmptySuffix,
	) -> Option<ItemId> {
		let started = self.start_item_from_text(store, text, empty_suffix)?;
		let item = started.item;
		self.finish_new_item(store, started);
		Some(item)
	}

	/// CR1, CR2, OC1: the first step of making the item a type text names: the item with its script's fields, fluid, look and model index.
	/// The caller runs the item's creation function now, so that it sees the script's fluid, and then calls
	/// [`ItemEnvironment::finish_new_item`]. The text is a full type or a short type, case sensitive; `Moveables.Moveable` makes the
	/// moveable item; with [`EmptySuffix::Allowed`] a name that ends in `Empty` and names no script makes the script without the ending
	/// when it has a fluid container.
	pub fn start_item_from_text(
		&self,
		store: &mut ItemStore,
		text: &str,
		empty_suffix: EmptySuffix,
	) -> Option<StartedItem> {
		let named = self.script_named(text, empty_suffix)?;
		let item = self.make_from_script(store, named.script);
		Some(StartedItem {
			item,
			emptied: named.emptied,
		})
	}

	/// OC1: the last step of making an item: a name that ended in `Empty` takes the fluid out of the container, after the creation function.
	pub fn finish_new_item(
		&self,
		store: &mut ItemStore,
		started: StartedItem,
	) {
		if started.emptied {
			store.fill_fluid_container(started.item, |container, _| container.empty());
		}
	}

	/// The script a type text names (CR1, CR2).
	fn script_named(
		&self,
		text: &str,
		empty_suffix: EmptySuffix,
	) -> Option<NamedScript<'_>> {
		if let Some(script) = self.catalog.get(&full_type_of(text)) {
			return Some(NamedScript {
				script,
				emptied: false,
			});
		}
		if text_is_a_moveable(text) {
			return self.catalog.get(MOVEABLE_FULL_TYPE).map(|script| NamedScript {
				script,
				emptied: false,
			});
		}
		if empty_suffix == EmptySuffix::NotAllowed {
			return None;
		}
		let without_suffix = text.strip_suffix(EMPTY_SUFFIX)?;
		let script = self.catalog.get(&full_type_of(without_suffix))?;
		has_fluid_container(script).then_some(NamedScript {
			script,
			emptied: true,
		})
	}

	fn make_from_script(
		&self,
		store: &mut ItemStore,
		script: &ItemScript,
	) -> ItemId {
		let item = store.create_item(script, &self.catalog);
		self.start_with_initial_fluid(store, item, script);
		start_with_model_index(store, item);
		self.start_with_look(store, item, script);
		self.start_with_moveable_weight(store, item, script);
		item
	}

	/// D22: a new moveable item weighs what its world sprite says (nothing when it has no name of its own).
	fn start_with_moveable_weight(
		&self,
		store: &mut ItemStore,
		item: ItemId,
		script: &ItemScript,
	) {
		let own_name = self.has_own_display_name(script);
		if let Some(weight) = moveable_instance_weight(script, own_name, &self.sprites) {
			store.item_mut(item).set_script_weight(weight);
		}
	}

	/// CR7: a new piece of clothing gets the look its clothing file allows.
	fn start_with_look(
		&self,
		store: &mut ItemStore,
		item: ItemId,
		script: &ItemScript,
	) {
		let look = script.clothing_item().and_then(|name| self.clothing.get(name));
		if let Some(look) = look {
			store.give_visual(item, &look);
		}
	}

	/// CR4: the fluid container of a new item holds the fluid its script lists.
	fn start_with_initial_fluid(
		&self,
		store: &mut ItemStore,
		item: ItemId,
		script: &ItemScript,
	) {
		let Some(component) = script
			.components()
			.iter()
			.find(|component| component.kind == ComponentKind::FluidContainer)
		else {
			return;
		};
		store.fill_fluid_container(item, |container, rng| {
			fill_new_item(container, component, &self.fluids, rng)
		});
	}
}

/// OC19: an item whose script lists models by index (or weapon sprites by index) is made with one of them, drawn uniformly.
fn start_with_model_index(
	store: &mut ItemStore,
	item: ItemId,
) {
	let count = store.item(item).facts().models().model_count();
	if count > 0 {
		store.draw_model_index(item, count);
	}
}

/// The full type a type text names: a text without a module is in `Base`.
fn full_type_of(text: &str) -> String {
	if text.contains('.') {
		text.to_owned()
	} else {
		format!("{DEFAULT_MODULE}.{text}")
	}
}

/// Whether the text is `Moveables.Moveable`.
fn text_is_a_moveable(text: &str) -> bool {
	text.strip_prefix(MOVEABLE_MODULE).and_then(|rest| rest.strip_prefix('.')) == Some("Moveable")
}

/// Whether the script has a fluid container component.
pub(crate) fn has_fluid_container(script: &ItemScript) -> bool {
	script.components().iter().any(|component| component.kind == ComponentKind::FluidContainer)
}

/// The sprite table of the install's tile files and entity scripts (the weight of a moveable item reads its pick-up weight).
fn read_sprites(install: &Path) -> Result<SpriteTable, String> {
	let sources = script_sources(install, &[]);
	let entities = read_entity_sprites(&sources).map_err(|e| e.to_string())?;
	Ok(load_sprite_table(&stock_tile_files(install), &[], &entities))
}

/// The English item name table; an install without it gives an empty table, so no moveable item has a name of its own.
fn read_item_names(install: &Path) -> ItemNameTable {
	let text = std::fs::read_to_string(install.join(ITEM_NAME_TABLE_PATH)).unwrap_or_default();
	ItemNameTable::from_json(&text)
}
