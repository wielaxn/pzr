//! The photo, doodle, postcard, snow globe, locket and dog tag creation functions (spec: sim/item-oncreate.md OC12): each draws a row of a
//! table and writes a name and mod data keys, nothing else.

use pz_data_items::creation_tables::{TableRow, stock_tables};
use pz_lua::{Exception, Value};

use super::draw::{
	COLLECTIBLE_KEY, HookItem, LITERATURE_TITLE, below, hook_item, pick, pick_weighted,
	set_mod_data, set_mod_text, set_name, text_of, text_with,
};
use crate::support::builder::Ctx;

const PHOTO_KEY_PREFIX: &str = "IGUI_Photo_";
const PET_NAME_KEY_PREFIX: &str = "IGUI_PetName_";
const PHOTO_OF: &str = "IGUI_PhotoOf";
const SNOW_GLOBE_OF: &str = "IGUI_SnowGlobeOf";
const LOCKET_TEXT: &str = "IGUI_LocketText";
const NAME_WITH_DISPLAY_NAME: &str = "IGUI_ItemWithDisplayName";
/// The random number of a photo, doodle or postcard title: 0 up to this many, exclusive.
const TITLE_NUMBER_BOUND: usize = 1_000_000;
const LOCKET_TYPE_TEXT: &str = "Locket";

/// What the functions of a photo kind differ in: the table and the beginning of the literature title.
struct PhotoKind {
	table: &'static str,
	title_start: &'static str,
}

const PHOTO: PhotoKind = PhotoKind {
	table: "photo_list",
	title_start: "OldPhoto",
};
const SECRET_PHOTO: PhotoKind = PhotoKind {
	table: "secret_photo_list",
	title_start: "SecretPhoto",
};
const RACY_PHOTO: PhotoKind = PhotoKind {
	table: "racy_photo_list",
	title_start: "RacyPhoto",
};
const VERY_OLD_PHOTO: PhotoKind = PhotoKind {
	table: "very_old_photo_list",
	title_start: "VeryOldPhoto",
};
const DOODLE: PhotoKind = PhotoKind {
	table: "doodle",
	title_start: "Doodle",
};
const DOODLE_KIDS: PhotoKind = PhotoKind {
	table: "doodle_kids",
	title_start: "Doodle",
};
const POSTCARD: PhotoKind = PhotoKind {
	table: "postcard",
	title_start: "Postcard",
};

fn photo_key(row: &TableRow) -> String {
	format!("{PHOTO_KEY_PREFIX}{}", row.id)
}

/// Draws a row of the kind's table and writes `Display name of Subject`, the collectible key and the title with a random number.
fn write_photo(
	c: &Ctx<'_, '_>,
	kind: &PhotoKind,
) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let row = pick(c, stock_tables().rows(kind.table));
	let key = photo_key(row);
	let number = below(c, TITLE_NUMBER_BOUND);
	set_name(c, item.id, &text_with(c, PHOTO_OF, &[&item.display_name, &text_of(c, &key)]))?;
	set_mod_text(c, item.id, COLLECTIBLE_KEY, &key)?;
	set_mod_text(c, item.id, LITERATURE_TITLE, &format!("{}_{key}_{number}", kind.title_start))
}

pub fn on_create_photo(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_photo(c, &PHOTO)
}

pub fn on_create_secret_photo(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_photo(c, &SECRET_PHOTO)
}

pub fn on_create_racy_photo(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_photo(c, &RACY_PHOTO)
}

pub fn on_create_very_old_photo(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_photo(c, &VERY_OLD_PHOTO)
}

pub fn on_create_doodle(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_photo(c, &DOODLE)
}

pub fn on_create_doodle_kids(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_photo(c, &DOODLE_KIDS)
}

pub fn on_create_postcard(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_photo(c, &POSTCARD)
}

/// A snow globe: a postcard place from the weighted table; the name is the collectible key too.
pub fn on_create_snow_globe(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let row = pick_weighted(c, stock_tables().rows("postcard_list"));
	let name = text_with(c, SNOW_GLOBE_OF, &[&item.display_name, &text_of(c, &photo_key(row))]);
	set_mod_text(c, item.id, COLLECTIBLE_KEY, &name)?;
	set_name(c, item.id, &name)
}

/// A locket: a photo subject; the collectible key is the item type and the photo key.
pub fn on_create_locket(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let row = pick(c, stock_tables().rows("locket"));
	let key = photo_key(row);
	set_name(c, item.id, &text_with(c, LOCKET_TEXT, &[&item.display_name, &text_of(c, &key)]))?;
	set_mod_text(c, item.id, COLLECTIBLE_KEY, &format!("{LOCKET_TYPE_TEXT}_{key}"))
}

/// A pet's dog tag: a pet name with as many chances as times the engine lists it.
pub fn on_create_dog_tag_pet(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item: HookItem = hook_item(c)?;
	let row = pick_weighted(c, stock_tables().rows("pet_name_list"));
	let pet = text_of(c, &format!("{PET_NAME_KEY_PREFIX}{}", row.id));
	let name = text_with(c, NAME_WITH_DISPLAY_NAME, &[&item.display_name, &pet]);
	set_mod_data(c, item.id, COLLECTIBLE_KEY, &Value::text(&name))?;
	set_name(c, item.id, &name)
}
