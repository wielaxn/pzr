//! The schematic, plan, sewing pattern and recipe clipping creation functions (spec: sim/item-oncreate.md OC13): each teaches one recipe, or
//! with a chance several, drawn from a list of recipe ids.

use pz_data_items::creation_tables::{TableRow, stock_tables};
use pz_items::inventory::ItemId;
use pz_lua::{Exception, Value};

use super::draw::{
	COLLECTIBLE_KEY, HookItem, below, hook_item, pick, quirks, recipe_name, set_mod_data, set_name,
	text_with,
};
use crate::support::builder::Ctx;
use crate::support::host::fail;

const NAME_WITHOUT_ISSUE: &str = "IGUI_MagazineNameNoIssue";
/// The most recipes one schematic teaches.
const MOST_RECIPES: i32 = 5;
const FOOD_RECIPE_TABLE: &str = "food_recipe_list";

/// One kind of schematic: its recipe list and the chance in percent that it teaches several recipes.
struct SchematicKind {
	table: &'static str,
	several_percent: usize,
}

const EXPLOSIVES: SchematicKind = SchematicKind {
	table: "explosive_schematic_list",
	several_percent: 40,
};
const MELEE_WEAPON: SchematicKind = SchematicKind {
	table: "melee_schematic_list",
	several_percent: 30,
};
const BLACKSMITH_TOOLS: SchematicKind = SchematicKind {
	table: "blacksmith_schematic_list",
	several_percent: 50,
};
const ARMOR: SchematicKind = SchematicKind {
	table: "armor_schematic_list",
	several_percent: 30,
};
const COOKWARE: SchematicKind = SchematicKind {
	table: "cookware_schematic_list",
	several_percent: 40,
};
const SURVIVAL: SchematicKind = SchematicKind {
	table: "survival_schematic_list",
	several_percent: 40,
};
const SEWING_PATTERN: SchematicKind = SchematicKind {
	table: "sewing_pattern_list",
	several_percent: 0,
};

/// How many recipes a schematic of a list of `list_size` recipes teaches: one, or with the stated chance `min(5, r)` for `r` uniform over 2 to
/// the list size. `below(n)` draws from 0 to n-1.
fn recipe_count(
	several_percent: usize,
	list_size: usize,
	below: &mut dyn FnMut(usize) -> usize,
) -> usize {
	if below(100) >= several_percent {
		return 1;
	}
	let largest = list_size.max(2) as i32;
	let drawn = 2 + below((largest - 1) as usize) as i32;
	drawn.min(MOST_RECIPES) as usize
}

fn write_schematic(
	c: &Ctx<'_, '_>,
	kind: &SchematicKind,
) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let rows = stock_tables().rows(kind.table);
	let count = recipe_count(kind.several_percent, rows.len(), &mut |bound| below(c, bound));
	let recipes: Vec<&TableRow> = (0..count).map(|_| pick(c, rows)).collect();
	let ids: Vec<String> = recipes.iter().map(|row| row.id.clone()).collect();
	set_learned_recipes(c, item.id, ids)?;
	if let [only] = recipes.as_slice() {
		name_after(c, &item, &recipe_name(c, &only.id))?;
	}
	Ok(())
}

/// Names the item `Display name: Recipe` and keeps that as its collectible key.
fn name_after(
	c: &Ctx<'_, '_>,
	item: &HookItem,
	recipe: &str,
) -> Result<(), Exception> {
	let name = text_with(c, NAME_WITHOUT_ISSUE, &[&item.display_name, recipe]);
	set_mod_data(c, item.id, COLLECTIBLE_KEY, &Value::text(&name))?;
	set_name(c, item.id, &name)
}

fn set_learned_recipes(
	c: &Ctx<'_, '_>,
	item: ItemId,
	recipes: Vec<String>,
) -> Result<(), Exception> {
	c.host.world_mut()?.items_mut().item_mut(item).creation_mut().set_learned_recipes(recipes);
	Ok(())
}

pub fn on_create_explosives_schematic(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_schematic(c, &EXPLOSIVES)
}

pub fn on_create_melee_weapon_schematic(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_schematic(c, &MELEE_WEAPON)
}

pub fn on_create_blacksmith_tools_schematic(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_schematic(c, &BLACKSMITH_TOOLS)
}

pub fn on_create_armor_schematic(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_schematic(c, &ARMOR)
}

pub fn on_create_cookware_schematic(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_schematic(c, &COOKWARE)
}

pub fn on_create_survival_schematic(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_schematic(c, &SURVIVAL)
}

pub fn on_create_sewing_pattern(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_schematic(c, &SEWING_PATTERN)
}

/// A cooking recipe clipping: one recipe of the food list. Its learned list holds the recipe's translated name (quirk Q336).
pub fn on_create_recipe_clipping(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let rows = stock_tables().rows(FOOD_RECIPE_TABLE);
	if rows.is_empty() {
		return Err(fail("no food recipes"));
	}
	let recipe = pick(c, rows);
	let translated = recipe_name(c, &recipe.id);
	let learned =
		clipping_entry(&recipe.id, &translated, quirks(c)?.clipping_learns_translated_name);
	set_learned_recipes(c, item.id, vec![learned])?;
	name_after(c, &item, &translated)
}

/// What a clipping's learned list holds: the recipe's translated name with quirk Q336, else the recipe id.
fn clipping_entry(
	recipe_id: &str,
	translated: &str,
	translated_name_quirk: bool,
) -> String {
	// pzr:quirk Q336 faithful.items.clipping-translated-name the clipping's learned list holds the recipe's translated name; the clean profile stores the recipe id as the schematics do
	if translated_name_quirk {
		translated.to_owned()
	} else {
		recipe_id.to_owned()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_faithful_clipping_keeps_the_translated_name_and_the_clean_one_the_id() {
		assert_eq!(
			clipping_entry("MakeCabbageRolls", "Make 4 Cabbage Rolls", true),
			"Make 4 Cabbage Rolls"
		);
		assert_eq!(
			clipping_entry("MakeCabbageRolls", "Make 4 Cabbage Rolls", false),
			"MakeCabbageRolls"
		);
	}

	/// A draw that answers from a list of numbers in turn.
	fn answers(numbers: &'static [usize]) -> impl FnMut(usize) -> usize {
		let mut at = 0;
		move |_| {
			let number = numbers[at];
			at += 1;
			number
		}
	}

	#[test]
	fn a_draw_above_the_chance_teaches_one_recipe() {
		assert_eq!(recipe_count(40, 15, &mut answers(&[40])), 1);
		assert_eq!(recipe_count(40, 15, &mut answers(&[99])), 1);
	}

	#[test]
	fn a_draw_below_the_chance_teaches_two_to_five_recipes() {
		assert_eq!(recipe_count(40, 15, &mut answers(&[39, 0])), 2);
		assert_eq!(recipe_count(40, 15, &mut answers(&[0, 13])), MOST_RECIPES as usize);
	}

	#[test]
	fn a_schematic_with_no_chance_teaches_one_recipe_whatever_is_drawn() {
		assert_eq!(recipe_count(0, 17, &mut answers(&[0])), 1);
	}

	#[test]
	fn a_list_of_two_recipes_teaches_two_at_most() {
		assert_eq!(recipe_count(100, 2, &mut answers(&[0, 0])), 2);
	}
}
