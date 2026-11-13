//! `ItemCodeOnCreate.onCreateRecipeMagazine`: a recipe magazine's title is its own full type (spec: sim/item-oncreate.md OC14). No draw.

use pz_lua::Exception;

use super::draw::{LITERATURE_TITLE, full_type, hook_item, set_mod_text};
use crate::support::builder::Ctx;

pub fn on_create_recipe_magazine(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let title = full_type(c, item.id)?;
	set_mod_text(c, item.id, LITERATURE_TITLE, &title)
}
