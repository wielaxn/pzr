//! `ItemCodeOnCreate.onCreateTVMagazine` and `onCreateHottieZ`: the two magazines of one title (spec: sim/item-oncreate.md OC10).

use pz_lua::{Exception, Value};

use super::draw::{LITERATURE_TITLE, hook_item, one_in, set_mod_data, set_mod_text, text_of};
use super::subject_magazine::{dated_name, draw_magazine_date};
use crate::support::builder::Ctx;

/// OC4: the earliest year of the TV magazine and of HottieZ.
const TV_EARLIEST_YEAR: i32 = 1953;
const HOTTIE_EARLIEST_YEAR: i32 = 1953;
/// OC10: the HunkZ variant's earliest year, and its chance of one in this many.
const HUNK_EARLIEST_YEAR: i32 = 1973;
const HUNK_ONE_IN: u32 = 20;
const TV_TYPE_TEXT: &str = "TVMagazine";
const HOTTIE_TYPE_TEXT: &str = "HottieZ";
const HUNK_TYPE_TEXT: &str = "HunkZ";
const HUNK_TITLE_KEY: &str = "IGUI_MagazineTitle_HunkZ";
const STATIC_MODEL_KEY: &str = "staticModel";
const WORLD_STATIC_MODEL_KEY: &str = "worldStaticModel";
const HUNK_STATIC_MODEL: &str = "HottieZ2";
const HUNK_WORLD_STATIC_MODEL: &str = "HottieZGround2";

pub fn on_create_tv_magazine(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let date = draw_magazine_date(c, item.id, TV_EARLIEST_YEAR, None)?;
	let name = dated_name(c, &item.display_name, date);
	set_mod_text(
		c,
		item.id,
		LITERATURE_TITLE,
		&format!("{TV_TYPE_TEXT}_{}_{}", date.month, date.year),
	)?;
	super::draw::set_name(c, item.id, &name)
}

pub fn on_create_hottie_z(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let hunk = one_in(c, HUNK_ONE_IN);
	let earliest = if hunk {
		HUNK_EARLIEST_YEAR
	} else {
		HOTTIE_EARLIEST_YEAR
	};
	let date = draw_magazine_date(c, item.id, earliest, None)?;
	let (title, type_text) = if hunk {
		(text_of(c, HUNK_TITLE_KEY), HUNK_TYPE_TEXT)
	} else {
		(item.display_name.clone(), HOTTIE_TYPE_TEXT)
	};
	// pzr:dev D290 the HunkZ texture is not set (the original names one); only the models are
	if hunk {
		set_mod_data(c, item.id, STATIC_MODEL_KEY, &Value::text(HUNK_STATIC_MODEL))?;
		set_mod_data(c, item.id, WORLD_STATIC_MODEL_KEY, &Value::text(HUNK_WORLD_STATIC_MODEL))?;
	}
	let name = dated_name(c, &title, date);
	set_mod_text(
		c,
		item.id,
		LITERATURE_TITLE,
		&format!("{type_text}_{}_{}", date.month, date.year),
	)?;
	super::draw::set_name(c, item.id, &name)
}
