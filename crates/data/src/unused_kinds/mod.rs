//! Script kinds with no stock block that a mod may still use: string lists, item filters, fluid filters, unique
//! recipes and legacy recipes (spec `spec/data/unused-kinds.md`).
//!
//! Read like the small kinds ([`crate::small_kinds::KindReader`]); [`UnusedKindReaders`] feeds a module block to the
//! five of them and [`UnusedKindCatalog`] has the lists.

mod fluid_filter;
mod item_filter;
mod legacy_recipe;
mod string_list;
#[cfg(test)]
mod tests;
mod unique_recipe;

pub use fluid_filter::{FluidFilter, FluidFilterSettings};
pub use item_filter::{ItemFilter, ItemList};
pub use legacy_recipe::{LEGACY_HEAT, LEGACY_STATION_MULTIPLIER, LegacyRecipe, LegacySource};
pub use string_list::StringList;
pub use unique_recipe::UniqueRecipe;

use crate::fluids::FluidCatalog;
use crate::recipes::WorldStartError;
use crate::script::{Block, DefinitionOrigin, LoadProblem};
use crate::small_kinds::KindReader;

/// The lists of the five kinds, each in the game's list order (modules as met, names in hash order).
#[derive(Debug, Clone, Default)]
pub struct UnusedKindCatalog {
    pub string_lists: Vec<StringList>,
    pub item_filters: Vec<ItemFilter>,
    pub fluid_filters: Vec<FluidFilter>,
    pub unique_recipes: Vec<UniqueRecipe>,
    pub legacy_recipes: Vec<LegacyRecipe>,
    pub problems: Vec<LoadProblem>,
}

impl UnusedKindCatalog {
    /// `getStringList(name)`.
    pub fn string_list(&self, name: &str) -> Option<&StringList> {
        self.string_lists.iter().find(|s| s.identity.name == name)
    }

    /// `getItemFilter(name)`.
    pub fn item_filter(&self, name: &str) -> Option<&ItemFilter> {
        self.item_filters.iter().find(|s| s.identity.name == name)
    }

    /// `getFluidFilter(name)`.
    pub fn fluid_filter(&self, name: &str) -> Option<&FluidFilter> {
        self.fluid_filters.iter().find(|s| s.identity.name == name)
    }

    /// `getUniqueRecipe(name)`.
    pub fn unique_recipe(&self, name: &str) -> Option<&UniqueRecipe> {
        self.unique_recipes.iter().find(|s| s.identity.name == name)
    }

    /// `getRecipe(name)`.
    pub fn legacy_recipe(&self, name: &str) -> Option<&LegacyRecipe> {
        self.legacy_recipes.iter().find(|s| s.identity.name == name)
    }

    /// L5: a fluid filter that names an unknown fluid or fluid category makes the world fail to load.
    pub fn world_start_errors(&self, fluids: &FluidCatalog) -> Vec<WorldStartError> {
        self.fluid_filters
            .iter()
            .flat_map(|filter| {
                filter
                    .settings
                    .unknown_names(fluids)
                    .into_iter()
                    .map(|name| WorldStartError {
                        subject: filter.identity.full_name(),
                        reason: format!("fluid or fluid category {name} not found"),
                    })
            })
            .collect()
    }
}

/// The readers of the five kinds, fed module by module.
#[derive(Default)]
pub struct UnusedKindReaders {
    string_lists: KindReader<StringList>,
    item_filters: KindReader<ItemFilter>,
    fluid_filters: KindReader<FluidFilter>,
    unique_recipes: KindReader<UniqueRecipe>,
    legacy_recipes: KindReader<LegacyRecipe>,
}

impl UnusedKindReaders {
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        self.string_lists.read_module(module, origin);
        self.item_filters.read_module(module, origin);
        self.fluid_filters.read_module(module, origin);
        self.unique_recipes.read_module(module, origin);
        self.legacy_recipes.read_module(module, origin);
    }

    pub fn finish(self) -> UnusedKindCatalog {
        let mut problems = Vec::new();
        let mut take = |found: Vec<LoadProblem>| problems.extend(found);
        let (string_lists, found) = self.string_lists.finish();
        take(found);
        let (item_filters, found) = self.item_filters.finish();
        take(found);
        let (fluid_filters, found) = self.fluid_filters.finish();
        take(found);
        let (unique_recipes, found) = self.unique_recipes.finish();
        take(found);
        let (legacy_recipes, found) = self.legacy_recipes.finish();
        take(found);
        UnusedKindCatalog {
            string_lists,
            item_filters,
            fluid_filters,
            unique_recipes,
            legacy_recipes,
            problems,
        }
    }
}
