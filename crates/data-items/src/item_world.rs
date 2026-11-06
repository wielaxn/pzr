//! The item side of the world: items, fluids and energies, craft recipes and evolved recipes read from the script
//! files, with the recipes linked to the items and the evolved recipes joined to them (spec item-scripts.md "Files
//! and order"; craft-recipes.md O6; evolved-recipes.md L5 to L8).
//!
//! The readers of the other script kinds are not here: `pz-content` feeds these readers and those of the other kinds
//! from the same pass over the files, and checks the world start for all of them.

use crate::evolved_recipes::{EvolvedRecipeCatalog, EvolvedRecipeReader, join_items};
use crate::fluids::{FluidCatalog, FluidReader};
use crate::items::{ItemLoad, ItemReader};
use crate::recipes::{
	CheckContext, RecipeCatalog, RecipeReader, WorldStartError, link_recipes, resolve_linked_items,
	view::{LineContext, all_items_order},
	world_start_errors,
};
use pz_data::DataError;
use pz_data::script::{Block, DefinitionOrigin, ScriptSource, read_all_script_files};

/// Everything the item readers produced from one install and its mods.
#[derive(Debug, Clone, Default)]
pub struct ItemWorld {
	pub items: ItemLoad,
	pub fluids: FluidCatalog,
	pub recipes: RecipeCatalog,
	pub evolved_recipes: EvolvedRecipeCatalog,
	/// L5 to L8: the evolved recipe names that items use but no script defines.
	evolved_join_errors: Vec<WorldStartError>,
}

impl ItemWorld {
	/// V7: the errors that refuse the world among the item, fluid and recipe scripts (empty when it can start): the
	/// recipe and filter checks, then the evolved recipe names no script defines. The timed action names the recipes
	/// are checked against are `recipes.timed_actions`.
	pub fn world_start_errors(&self) -> Vec<WorldStartError> {
		let by_tag = self.line_context().by_tag;
		let carried_tags = by_tag.keys().map(String::as_str).collect();
		let context = CheckContext {
			items: &self.items.catalog,
			fluids: &self.fluids,
			recipes: &self.recipes,
			carried_tags,
		};
		let mut errors = world_start_errors(&context);
		errors.extend(self.evolved_join_errors.iter().cloned());
		errors
	}

	/// U6: applies the first reads of the linked recipe values in the order Lua reads the items (full types).
	pub fn read_recipe_values_in_order(&mut self, read_order: &[String]) {
		resolve_linked_items(&mut self.items.catalog, &self.recipes, read_order);
	}

	/// The line context recipe values are computed against (all-items order, items by tag).
	fn line_context(&self) -> LineContext<'_> {
		LineContext::new(&self.items.catalog, &self.fluids, &self.recipes.modules)
	}

	/// L5 to L8: the items join the evolved recipes they name; the entries that name no recipe refuse the world.
	fn join_evolved_recipes(&mut self) -> Vec<WorldStartError> {
		let item_order = all_items_order(&self.items.catalog, &self.recipes.modules);
		join_items(
			&mut self.evolved_recipes.recipes,
			&self.items.catalog,
			&item_order,
		)
		.into_iter()
		.map(|missing| WorldStartError {
			subject: missing.item_full_type,
			reason: format!(
				"evolved recipe or template {} not found",
				missing.recipe_key
			),
		})
		.collect()
	}
}

/// The readers of the item kinds, fed module by module.
#[derive(Default)]
pub struct ItemWorldReaders {
	items: ItemReader,
	fluids: FluidReader,
	recipes: RecipeReader,
	evolved_recipes: EvolvedRecipeReader,
}

impl ItemWorldReaders {
	/// Gives one module block to each reader.
	pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
		self.items.read_module(module, origin);
		self.fluids.read_module(module, origin);
		self.recipes.read_module(module, origin);
		self.evolved_recipes.read_module(module, origin);
	}

	/// Registers everything, links the recipes to the items (O6) and joins the evolved recipes.
	pub fn finish(self) -> ItemWorld {
		let mut world = ItemWorld {
			items: self.items.finish(),
			fluids: self.fluids.finish(),
			recipes: self.recipes.finish(),
			evolved_recipes: self.evolved_recipes.finish(),
			evolved_join_errors: Vec::new(),
		};
		let by_tag = world.line_context().by_tag;
		link_recipes(&mut world.items.catalog, &world.recipes, &by_tag);
		world.evolved_join_errors = world.join_evolved_recipes();
		world
	}
}

/// Reads every script file of the sources (base game first, then mods in enabled order) once into the item side of
/// the world, and links the recipes to the items (O6).
pub fn load_item_world(sources: &[ScriptSource]) -> Result<ItemWorld, DataError> {
	let mut readers = ItemWorldReaders::default();
	let file_problems = read_all_script_files(sources, |module, origin| {
		readers.read_module(module, origin)
	})?;
	let mut world = readers.finish();
	world.items.problems.extend(file_problems);
	Ok(world)
}
