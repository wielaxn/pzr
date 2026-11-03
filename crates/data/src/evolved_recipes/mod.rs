//! Evolved recipe scripts (spec `spec/data/evolved-recipes.md`): `evolvedrecipe` blocks merged into recipes, the
//! items that join them, and the lookup of the recipes offered for an item.
//!
//! [`EvolvedRecipeReader::read_module`] takes the module blocks of every script file in load order;
//! [`EvolvedRecipeReader::finish`] gives the [`EvolvedRecipeCatalog`] in the game's list order (O-E1). Items join
//! afterwards with [`join_items`], once all items are known.

mod join;
mod recipe;

pub use join::{MissingRecipe, join_items};
pub use recipe::{EvolvedRecipe, JoinedItem};

use crate::script::{Block, DefinitionOrigin, LoadProblem, ScriptRegistry, name_without_kind_word};

const EVOLVED_RECIPE_KIND: &str = "evolvedrecipe";
const DEFAULT_MODULE: &str = "Base";

/// The loaded recipes in list order (O-E1).
#[derive(Debug, Clone, Default)]
pub struct EvolvedRecipeCatalog {
    pub recipes: Vec<EvolvedRecipe>,
    pub problems: Vec<LoadProblem>,
}

impl EvolvedRecipeCatalog {
    /// The recipe of module `Base` with this name (`getEvolvedRecipe(name)`).
    pub fn get(&self, name: &str) -> Option<&EvolvedRecipe> {
        self.recipes
            .iter()
            .find(|r| r.identity.module == DEFAULT_MODULE && r.identity.name == name)
    }

    /// K1: the recipes, in list order, that can start from or continue an item of this full type: those whose
    /// base or result item it is, and for a cooked item only those that accept cooked food.
    pub fn offered_for(&self, item_full_type: &str, item_is_cooked: bool) -> Vec<&EvolvedRecipe> {
        self.recipes
            .iter()
            .filter(|r| {
                let names_item = r.base_item.as_deref() == Some(item_full_type)
                    || r.result_item.as_deref() == Some(item_full_type);
                names_item && (!item_is_cooked || r.add_ingredient_if_cooked)
            })
            .collect()
    }
}

/// Collects evolved recipe definitions in load order.
pub struct EvolvedRecipeReader {
    registry: ScriptRegistry<EvolvedRecipe>,
}

impl Default for EvolvedRecipeReader {
    fn default() -> Self {
        EvolvedRecipeReader {
            registry: ScriptRegistry::new(EVOLVED_RECIPE_KIND),
        }
    }
}

impl EvolvedRecipeReader {
    /// Reads the `evolvedrecipe` blocks of one module block.
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let module_name = module.name();
        self.registry.note_module(module_name);
        for block in module
            .children()
            .filter(|b| b.kind() == EVOLVED_RECIPE_KIND)
        {
            let name = name_without_kind_word(block.header, EVOLVED_RECIPE_KIND);
            self.registry.define(
                (module_name, &name),
                block.text,
                origin,
                || EvolvedRecipe::new(module_name, &name),
                |recipe| recipe.apply_block(block),
            );
        }
    }

    /// E6, O-E1: the recipes that loaded, in list order.
    pub fn finish(self) -> EvolvedRecipeCatalog {
        let (recipes, problems) = self.registry.finish();
        EvolvedRecipeCatalog { recipes, problems }
    }
}

#[cfg(test)]
mod tests;
