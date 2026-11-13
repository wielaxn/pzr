//! `ItemCodeOnCreate.onCreateScarecrow` and `onCreateSkeletonDisplay` (spec: sim/item-oncreate.md OC18): the item stands for a mannequin of a script.
//!
//! The stock makes the mannequin at an unplaced position and keeps its saved state in the item; nothing of it is visible to Lua. We keep the
//! script's name in the item, for the code that places it (open question `sim.items.mannequin.moveable.001`).

use pz_lua::Exception;

use super::draw::{hook_item, set_name};
use crate::support::builder::Ctx;

const SCARECROW_SCRIPT: &str = "MannequinScarecrow02";
const SKELETON_SCRIPT: &str = "MannequinSkeleton01";
/// The names the items show (measured: `Scarecrow` and `Mannequin`), looked up in the moveable names of the language in force.
const SCARECROW_NAME: &str = "Scarecrow";
const SKELETON_NAME: &str = "Mannequin";

fn make_mannequin(
	c: &Ctx<'_, '_>,
	script: &str,
	name: &str,
) -> Result<(), Exception> {
	let item = hook_item(c)?;
	c.host.world_mut()?.items_mut().item_mut(item.id).creation_mut().set_mannequin_script(script);
	let shown = c.host.client().texts.borrow().translator().moveable_display_name(name);
	set_name(c, item.id, &shown)
}

pub fn on_create_scarecrow(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	make_mannequin(c, SCARECROW_SCRIPT, SCARECROW_NAME)
}

pub fn on_create_skeleton_display(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	make_mannequin(c, SKELETON_SCRIPT, SKELETON_NAME)
}
