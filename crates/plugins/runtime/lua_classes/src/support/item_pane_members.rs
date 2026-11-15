//! The members of an item that the inventory pane, the loot window, the hotbar and the tooltip read: its icon texture, its script object, its item
//! type and its heat (spec: sim/inventory-engine.md SU2; ui/textures.md X18, X23).

use pz_items::inventory::ItemClass;
use pz_lua::{Exception, ParamType, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::client::item_book::ICON_TEXTURE_PREFIX;
use crate::support::client::item_textures::{item_icon_texture, texture_object};
use crate::support::client::state_class::object;
use crate::support::container_finders::request::tag_text;
use crate::support::item_calls::read_item;
use crate::support::item_calls::this_item;
use crate::support::params::class;
use crate::support::target::Target;

/// The script keys that name the mask pictures an icon is drawn with.
const COLOUR_MASK_KEY: &str = "iconcolormask";
const FLUID_MASK_KEY: &str = "iconfluidmask";
/// The class of a script object (`getScriptItem`).
const SCRIPT_CLASS: &str = "Item";
/// The heat of an item nothing has warmed or cooled (inventory-engine.md CR4: a new item's heat is 1).
/// The item type of a script that names none (inventory-engine.md SU4: a plain item).
const PLAIN_ITEM_TYPE: &str = "base:normal";
/// The alpha of an item's tint.
const OPAQUE: f32 = 1.0;
const NEUTRAL_HEAT: f32 = 1.0;

/// Adds the members to `InventoryItem`.
pub fn item_pane_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getTex", &[], "Texture", icon_texture)
		.method("getTexture", &[], "Texture", icon_texture)
		.method("getR", &[], "float", |c| tint_channel(c, 0))
		.method("getG", &[], "float", |c| tint_channel(c, 1))
		.method("getB", &[], "float", |c| tint_channel(c, 2))
		// pzr:dev D541 the tint of an item is always opaque: no rule fades an item, so its alpha is the full 1
		.method("getA", &[], "float", |_| Ok(Return::Float(OPAQUE)))
		.method("getVisual", &[], "ItemVisual", item_visual)
		.method("getTextureColorMask", &[], "Texture", |c| mask_texture(c, COLOUR_MASK_KEY))
		.method("getTextureFluidMask", &[], "Texture", |c| mask_texture(c, FLUID_MASK_KEY))
		.method("hasWorldItem", &[], "boolean", |c| {
			let item = this_item(c)?;
			Ok(Return::Bool(c.host.world()?.items().floor_square_of(item).is_some()))
		})
		.method("getScriptItem", &[], "Item", script_object)
		.method("isItemType", &[class("ItemType")], "boolean", is_item_type)
		.method("IsLiterature", &[], "boolean", |c| is_kind(c, ItemClass::Literature))
		.method("IsMap", &[], "boolean", |c| is_kind(c, ItemClass::Map))
		// pzr:dev D542 no item is a human corpse: a body is a body object of its own (D442), never an item of the lists
		.method("isHumanCorpse", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("IsWeapon", &[], "boolean", |c| is_kind(c, ItemClass::Weapon))
		// pzr:dev D540 an item's own heat and its heat in a container answer the neutral 1: no rule warms or cools an item yet
		.method("getItemHeat", &[], "float", |_| Ok(Return::Float(NEUTRAL_HEAT)))
		.method("getInvHeat", &[], "float", |_| Ok(Return::Float(NEUTRAL_HEAT)))
}

/// The members that answer a plain "no" or do nothing, because the state they ask about is not kept: media heard or seen, recipes a player favours,
/// the unwanted mark, the ageing and wetting an item does on its own.
// pzr:dev D542 a media item is never heard or seen, no recipe is a favourite, no item is marked unwanted or without recipes, and an item's age and wetness do not move on their own: none of that state is kept yet
pub fn item_neutral_members(b: ClassBuilder) -> ClassBuilder {
	let b = ["hasBeenHeard", "hasBeenSeen", "isFavouriteRecipeInput", "isNoRecipes", "isUnwanted"]
		.into_iter()
		.fold(b, |b, name| answer_for_any_arguments(b, name, "boolean", no));
	["updateAge", "updateWetness", "setNoRecipes", "setUnwanted"]
		.into_iter()
		.fold(b, |b, name| answer_for_any_arguments(b, name, "void", nothing_returned))
}

/// The most arguments of the calls that [`answer_for_any_arguments`] takes: a player, a flag.
const MOST_ARGUMENTS: usize = 2;

fn no(_: &Ctx<'_, '_>) -> Result<Return, Exception> {
	Ok(Return::Bool(false))
}

fn nothing_returned(_: &Ctx<'_, '_>) -> Result<Return, Exception> {
	Ok(Return::Void)
}

/// `name` with no arguments up to [`MOST_ARGUMENTS`] arguments of any kind, answered by `answer`.
fn answer_for_any_arguments(
	b: ClassBuilder,
	name: &str,
	returns: &str,
	answer: fn(&Ctx<'_, '_>) -> Result<Return, Exception>,
) -> ClassBuilder {
	(0..=MOST_ARGUMENTS)
		.fold(b, |b, count| b.method(name, &vec![ParamType::Object; count], returns, answer))
}

fn is_kind(
	c: &Ctx<'_, '_>,
	kind: ItemClass,
) -> Result<Return, Exception> {
	Ok(Return::Bool(read_item(c, |item| item.class() == kind)?))
}

/// The mask picture the script names under `key`, found like the icon (`Item_<name>`); nil when the script names none or the install has no such picture.
fn mask_texture(
	c: &Ctx<'_, '_>,
	key: &str,
) -> Result<Return, Exception> {
	let full_type = read_item(c, |item| item.full_type().to_owned())?;
	let world = c.host.world()?;
	let Ok(data) = world.item_data() else {
		return Ok(Return::Null);
	};
	let name = data
		.catalog
		.get(&full_type)
		.and_then(|script| script.key_text(key).map(|mask| format!("{ICON_TEXTURE_PREFIX}{mask}")));
	Ok(name.map_or(Return::Null, |name| texture_object(c.host.client(), &name)))
}

/// The look the item has when worn (a bag worn on the back has one); nil for an item with none.
fn item_visual(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let has_look = read_item(c, |item| item.visual().is_some())?;
	let item = this_item(c)?;
	let world = c.host.world()?;
	Ok(if has_look {
		c.host.object(&world, Target::ItemVisual(item))
	} else {
		Return::Null
	})
}

/// One channel of the item's tint (the colour a creation function gave it; white until one does).
fn tint_channel(
	c: &Ctx<'_, '_>,
	channel: usize,
) -> Result<Return, Exception> {
	Ok(Return::Float(read_item(c, |item| item.creation().colour()[channel])?))
}

/// The icon texture of the item (spec/ui/textures.md X18); nil when its type has none.
fn icon_texture(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let full_type = read_item(c, |item| item.full_type().to_owned())?;
	Ok(item_icon_texture(c.host.client(), &full_type))
}

/// The script object of the item, found by its full type; nil when the client has no script of that type.
fn script_object(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let full_type = read_item(c, |item| item.full_type().to_owned())?;
	let state = c.host.client();
	let position = state.items.borrow().position_of(&full_type);
	Ok(position.map_or(Return::Null, |at| object(SCRIPT_CLASS, at as u64)))
}

/// Whether the item's script says it is of the item type the argument stands for (an `ItemType` constant prints as the type's stored form).
fn is_item_type(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let wanted = tag_text(c, 0)?;
	let full_type = read_item(c, |item| item.full_type().to_owned())?;
	let world = c.host.world()?;
	let Ok(data) = world.item_data() else {
		return Ok(Return::Bool(false));
	};
	let own = data.catalog.get(&full_type).and_then(|script| script.item_type().map(str::to_owned));
	Ok(Return::Bool(own.as_deref().unwrap_or(PLAIN_ITEM_TYPE) == wanted))
}
