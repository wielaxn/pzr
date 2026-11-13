//! What the creation functions share: the draws (uniform, weighted, one in n), the translated texts with arguments, the item the function
//! was called with and the writes to its name and mod data (spec: sim/item-oncreate.md OC2, OC3).
//!
//! Every draw runs over table rows and the text is made after it, never the other way round (OC: "draw over rows, then translate"): two
//! rows can share a text.

use pz_actors::OptionSource;
use pz_data_items::creation_tables::TableRow;
use pz_data_text::translations::TextArg;
use pz_items::inventory::ItemId;
use pz_items::quirks::Quirks;
use pz_lua::{Exception, Value};

use crate::support::builder::Ctx;
use crate::support::host::fail;
use crate::support::item_names::display_name;

/// The sandbox option that says in which year the game starts, counted from the first year.
const START_YEAR_OPTION: &str = "StartYear";
/// OC4: the year of the outbreak, the first year of the game; the start year is this plus the option minus one.
pub const FIRST_YEAR: i32 = 1993;
/// The mod data key every literature function puts the item's title in.
pub const LITERATURE_TITLE: &str = "literatureTitle";
/// The mod data key a collectible puts its name in.
pub const COLLECTIBLE_KEY: &str = "collectibleKey";

/// The item the function was called with and what its name is made from.
pub struct HookItem {
	pub id: ItemId,
	/// The script's display name, before the function renames the item.
	pub display_name: String,
}

/// The item the hook was called with.
pub fn hook_item(c: &Ctx<'_, '_>) -> Result<HookItem, Exception> {
	let id = c.item_arg(0)?;
	let world = c.host.world()?;
	let display = display_name(c.host, world.items().item(id));
	Ok(HookItem {
		id,
		display_name: display,
	})
}

/// A number below `bound`, every value with the same chance; 0 when the bound is 0.
pub fn below(
	c: &Ctx<'_, '_>,
	bound: usize,
) -> usize {
	if bound == 0 {
		return 0;
	}
	let at = (c.host.next_fraction() * bound as f64) as usize;
	at.min(bound - 1)
}

/// A number from `low` to `high` inclusive, every value with the same chance.
pub fn in_range(
	c: &Ctx<'_, '_>,
	low: i32,
	high: i32,
) -> i32 {
	low + below(c, (high - low + 1).max(1) as usize) as i32
}

/// An element chosen with equal chance (the list is not empty).
pub fn pick<'a, T>(
	c: &Ctx<'_, '_>,
	list: &'a [T],
) -> &'a T {
	&list[below(c, list.len())]
}

/// A row chosen with as many chances as its weight (the table is not empty).
pub fn pick_weighted<'a>(
	c: &Ctx<'_, '_>,
	rows: &'a [TableRow],
) -> &'a TableRow {
	let total: u32 = rows.iter().map(|row| row.weight).sum();
	let mut left = below(c, total as usize) as u32;
	for row in rows {
		if left < row.weight {
			return row;
		}
		left -= row.weight;
	}
	&rows[rows.len() - 1]
}

/// True with the chance of one in `n`.
pub fn one_in(
	c: &Ctx<'_, '_>,
	n: u32,
) -> bool {
	below(c, n as usize) == 0
}

/// The start year of the game: the first year plus the sandbox option `StartYear` minus one (never the clock).
pub fn start_year(c: &Ctx<'_, '_>) -> i32 {
	let option = c.host.options().sandbox_whole(START_YEAR_OPTION).unwrap_or(1) as i32;
	FIRST_YEAR + option - 1
}

/// The quirk switches in force.
pub fn quirks(c: &Ctx<'_, '_>) -> Result<Quirks, Exception> {
	Ok(*c.host.world()?.items().quirks())
}

/// The text of a key with arguments in the language in force; the key when the language has none.
pub fn text_with(
	c: &Ctx<'_, '_>,
	key: &str,
	args: &[&str],
) -> String {
	let args: Vec<TextArg> = args.iter().map(|arg| TextArg::Text((*arg).to_owned())).collect();
	c.host.client().texts.borrow().get_text_or_null(key, &args).unwrap_or_else(|| key.to_owned())
}

/// The text of a key in the language in force.
pub fn text_of(
	c: &Ctx<'_, '_>,
	key: &str,
) -> String {
	text_with(c, key, &[])
}

/// The translated name of a recipe id.
pub fn recipe_name(
	c: &Ctx<'_, '_>,
	recipe: &str,
) -> String {
	c.host.client().texts.borrow().translator().recipe_name(recipe)
}

/// Puts the text `value` under `key` in the item's mod data table.
pub fn set_mod_text(
	c: &Ctx<'_, '_>,
	item: ItemId,
	key: &str,
	value: &str,
) -> Result<(), Exception> {
	set_mod_data(c, item, key, &Value::text(value))
}

/// Puts `value` under `key` in the item's mod data table.
pub fn set_mod_data(
	c: &Ctx<'_, '_>,
	item: ItemId,
	key: &str,
	value: &Value,
) -> Result<(), Exception> {
	let table = c.host.item_mod_data(c.lua(), item)?;
	table.set_str(key, value).map_err(|e| fail(e.to_string()))
}

/// Gives the item a name of its own.
pub fn set_name(
	c: &Ctx<'_, '_>,
	item: ItemId,
	name: &str,
) -> Result<(), Exception> {
	c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_name(name.to_owned());
	Ok(())
}

/// Whether the item's script gives it the tag, in stored form (`base:new`).
pub fn has_tag(
	c: &Ctx<'_, '_>,
	item: ItemId,
	tag: &str,
) -> Result<bool, Exception> {
	Ok(c.host.world()?.items().item(item).facts().has_tag(tag))
}

/// The full type of the item (`Base.Magazine`).
pub fn full_type(
	c: &Ctx<'_, '_>,
	item: ItemId,
) -> Result<String, Exception> {
	Ok(c.host.world()?.items().item(item).full_type().to_owned())
}
