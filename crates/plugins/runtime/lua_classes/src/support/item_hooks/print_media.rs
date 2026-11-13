//! The print media table written into an item's mod data (spec: sim/item-oncreate.md OC5), and the creation functions of the catalogue, the RPG
//! manual, the brochure and the fliers that use it or a table of the same kind.

use pz_data_items::creation_tables::stock_tables;
use pz_items::inventory::ItemId;
use pz_lua::{Exception, Value};

use super::draw::{
	LITERATURE_TITLE, hook_item, pick, set_mod_data, set_mod_text, set_name, text_of, text_with,
};
use crate::support::builder::Ctx;

const PRINT_MEDIA_KEY: &str = "printMedia";
const TITLE_KEY_PREFIX: &str = "Print_Media_";
const TITLE_KEY_SUFFIX: &str = "_title";
const INFO_KEY_SUFFIX: &str = "_info";
const TEXT_KEY_PREFIX: &str = "Print_Text_";
const NEWSPAPER_NAME: &str = "IGUI_Newspaper_Name";
const NAME_WITHOUT_ISSUE: &str = "IGUI_MagazineNameNoIssue";
const NOLANS_FLIER_ID: &str = "NolansUsedCars";
const BROCHURE_TABLE: &str = "brochure";
const FLIER_TABLE: &str = "flier";
const CATALOGUE_TABLE: &str = "catalogue";
const RPG_MANUAL_TABLE: &str = "rpg_manual";
const CATALOGUE_TYPE_TEXT: &str = "Catalog";
const RPG_MANUAL_TYPE_TEXT: &str = "RPGmanual";
const CATALOGUE_KEY_PREFIX: &str = "IGUI_";
const RPG_KEY_PREFIX: &str = "IGUI_RPG_";

/// The key of the title text of a print medium (`Print_Media_<id>_title`).
pub fn title_key(id: &str) -> String {
	format!("{TITLE_KEY_PREFIX}{id}{TITLE_KEY_SUFFIX}")
}

/// Writes the `printMedia` table of a medium: the four texts and the lower case registry id (`paper_id`).
pub fn write_print_media(
	c: &Ctx<'_, '_>,
	item: ItemId,
	id: &str,
	paper_id: &str,
) -> Result<(), Exception> {
	let table = c.lua().create_table();
	let fields = [
		("title", title_key(id)),
		("info", format!("{TITLE_KEY_PREFIX}{id}{INFO_KEY_SUFFIX}")),
		("text", format!("{TEXT_KEY_PREFIX}{id}{INFO_KEY_SUFFIX}")),
		("id", paper_id.to_owned()),
	];
	for (key, value) in fields {
		table
			.set_str(key, &Value::text(&value))
			.map_err(|e| crate::support::host::fail(e.to_string()))?;
	}
	set_mod_data(c, item, PRINT_MEDIA_KEY, &Value::Table(table))
}

/// Names a brochure or flier `Display name: Title` and writes its print media.
fn write_medium(
	c: &Ctx<'_, '_>,
	item: ItemId,
	display_name: &str,
	id: &str,
) -> Result<(), Exception> {
	write_print_media(c, item, id, &id.to_ascii_lowercase())?;
	let title = text_of(c, &title_key(id));
	set_name(c, item, &text_with(c, NEWSPAPER_NAME, &[display_name, &title]))?;
	set_mod_text(c, item, LITERATURE_TITLE, &title_key(id))
}

fn write_drawn_medium(
	c: &Ctx<'_, '_>,
	table: &str,
) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let row = pick(c, stock_tables().rows(table));
	write_medium(c, item.id, &item.display_name, &row.id)
}

pub fn on_create_brochure(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_drawn_medium(c, BROCHURE_TABLE)
}

pub fn on_create_flier(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_drawn_medium(c, FLIER_TABLE)
}

pub fn on_create_flier_nolan(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	write_medium(c, item.id, &item.display_name, NOLANS_FLIER_ID)
}

/// The text a business card shows for Nolan's job: the title of the fixed flier.
pub fn nolans_title(c: &Ctx<'_, '_>) -> String {
	text_of(c, &title_key(NOLANS_FLIER_ID))
}

/// A catalogue or manual: named `Display name: Title` from the key `<prefix><id>`, its literature title the item type and that key.
fn write_titled(
	c: &Ctx<'_, '_>,
	table: &str,
	key_prefix: &str,
	type_text: &str,
) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let row = pick(c, stock_tables().rows(table));
	let key = format!("{key_prefix}{}", row.id);
	set_name(
		c,
		item.id,
		&text_with(c, NAME_WITHOUT_ISSUE, &[&item.display_name, &text_of(c, &key)]),
	)?;
	set_mod_text(c, item.id, LITERATURE_TITLE, &format!("{type_text}_{key}"))
}

pub fn on_create_catalogue(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_titled(c, CATALOGUE_TABLE, CATALOGUE_KEY_PREFIX, CATALOGUE_TYPE_TEXT)
}

pub fn on_create_rpg_manual(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_titled(c, RPG_MANUAL_TABLE, RPG_KEY_PREFIX, RPG_MANUAL_TYPE_TEXT)
}
