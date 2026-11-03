//! Craft recipe scripts (spec `spec/data/craft-recipes.md`): `craftRecipe` blocks and the `CraftRecipe` component of
//! `entity` blocks, merged, ordered and linked to the items they use and make.
//!
//! [`RecipeReader::read_module`] takes the module blocks of every script file in load order and
//! [`RecipeReader::finish`] gives the [`RecipeCatalog`] in the game's list orders (O2, O3). Linking at world start
//! ([`link_recipes`]) fills each item's recipe values (U1 to U5); [`resolve_linked_items`] applies the linked-item
//! rule U6 for a given read order. [`view`] computes the values of input and output lines that depend on the
//! items and fluids (L4, L7, K2).

mod checks;
mod lines;
mod link;
mod names;
mod recipe;
pub mod view;

pub use checks::{CheckContext, WorldStartError, world_start_errors};
pub use lines::{Amount, FluidMode, InputLine, ItemMode, OutputLine, OutputResult, Resource};
pub use link::{find_item, link_recipes, resolve_linked_items};
pub(crate) use names::table_rows;
pub use names::{Perk, perk_index, perks, tag_hash};
pub use recipe::{CraftRecipe, ENTITY_RECIPE_TAG, ItemMapper, SkillLevel};

use std::collections::{HashMap, HashSet};

use crate::hashing::in_hash_order;
use crate::script::{Block, DefinitionOrigin, LoadProblem};

const CRAFT_RECIPE_KIND: &str = "craftRecipe";
const ENTITY_KIND: &str = "entity";
const TIMED_ACTION_KIND: &str = "timedAction";
const COMPONENT_KIND: &str = "component";
const CRAFT_RECIPE_COMPONENT: &str = "CraftRecipe";

/// The recipes and the names they refer to.
#[derive(Debug, Clone, Default)]
pub struct RecipeCatalog {
    /// `getAllCraftRecipes` order (O2).
    pub craft_recipes: Vec<CraftRecipe>,
    /// `getAllBuildableRecipes` order (O3).
    pub entity_recipes: Vec<CraftRecipe>,
    /// Modules in the order first met while reading files.
    pub modules: Vec<String>,
    /// Full names of the `timedAction` blocks (V6).
    pub timed_actions: HashSet<String>,
    /// Source id of the last script file read; every entity recipe shows it (N3).
    pub last_source_id: String,
    pub problems: Vec<LoadProblem>,
}

impl RecipeCatalog {
    /// A craftRecipe recipe of this name (without module) that cannot be researched exists (U6).
    pub fn names_unresearchable_craft_recipe(&self, name: &str) -> bool {
        self.craft_recipes
            .iter()
            .any(|r| r.identity.name == name && !view::can_be_researched(r))
    }
}

/// Collects recipes in load order.
#[derive(Debug, Default)]
pub struct RecipeReader {
    recipes: Vec<CraftRecipe>,
    slots: HashMap<String, usize>,
    removed: HashSet<String>,
    entity_recipes: HashMap<String, CraftRecipe>,
    entity_names: Vec<(String, String)>,
    modules: Vec<String>,
    timed_actions: HashSet<String>,
    last_source_id: String,
    problems: Vec<LoadProblem>,
}

impl RecipeReader {
    /// Reads the recipe, entity and timed action blocks of one module block.
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let module_name = module.name();
        if !self.modules.iter().any(|m| m == module_name) {
            self.modules.push(module_name.to_owned());
        }
        self.last_source_id = origin.source_id.to_owned();
        for block in module.children() {
            match block.kind() {
                CRAFT_RECIPE_KIND => self.read_craft_recipe(module_name, block, origin),
                ENTITY_KIND => self.read_entity(module_name, block, origin),
                TIMED_ACTION_KIND => {
                    self.timed_actions
                        .insert(format!("{module_name}.{}", block.name()));
                }
                _ => {}
            }
        }
    }

    /// M2, M4: definitions of one full name apply onto one recipe; a reading error removes it.
    fn read_craft_recipe(&mut self, module: &str, block: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let full_name = format!("{module}.{}", block.name());
        if self.removed.contains(&full_name) {
            return;
        }
        let slot = *self.slots.entry(full_name.clone()).or_insert_with(|| {
            self.recipes
                .push(CraftRecipe::new(module, block.name(), false));
            self.recipes.len() - 1
        });
        if let Err(reason) = self.recipes[slot].apply_block(block, Some(origin)) {
            self.remove(full_name, origin, reason);
        }
    }

    /// N1: an entity with a `CraftRecipe` component has a recipe of its name; a later one replaces it.
    fn read_entity(&mut self, module: &str, block: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let full_name = format!("{module}.{}", block.name());
        if !self
            .entity_names
            .iter()
            .any(|(m, n)| m == module && n == block.name())
        {
            self.entity_names
                .push((module.to_owned(), block.name().to_owned()));
        }
        let component = block
            .children()
            .find(|c| c.kind() == COMPONENT_KIND && c.name() == CRAFT_RECIPE_COMPONENT);
        let Some(component) = component else {
            return;
        };
        let mut recipe = CraftRecipe::new(module, block.name(), true);
        match recipe.apply_block(component, None) {
            Ok(()) => {
                self.entity_recipes.insert(full_name, recipe);
            }
            Err(reason) => {
                self.entity_recipes.remove(&full_name);
                self.remove(full_name, origin, reason);
            }
        }
    }

    fn remove(&mut self, full_name: String, origin: DefinitionOrigin<'_>, reason: String) {
        self.problems.push(LoadProblem::ScriptRemoved {
            kind: CRAFT_RECIPE_KIND,
            full_name: full_name.clone(),
            file_name: origin.file_name.to_owned(),
            reason,
        });
        self.removed.insert(full_name);
    }

    /// O2 and O3: the loaded recipes in list order.
    pub fn finish(self) -> RecipeCatalog {
        let loaded: Vec<CraftRecipe> = self
            .recipes
            .into_iter()
            .filter(|r| {
                !self.removed.contains(&r.identity.full_name()) && r.enabled && !r.debug_only
            })
            .collect();
        let craft_recipes = by_module_in_hash_order(&self.modules, loaded);
        let mut entity_recipes = Vec::new();
        for module in &self.modules {
            let names: Vec<&String> = self
                .entity_names
                .iter()
                .filter(|(m, _)| m == module)
                .map(|(_, n)| n)
                .collect();
            for index in in_hash_order(&names) {
                let full_name = format!("{module}.{}", names[index]);
                if let Some(recipe) = self.entity_recipes.get(&full_name) {
                    entity_recipes.push(recipe.clone());
                }
            }
        }
        RecipeCatalog {
            craft_recipes,
            entity_recipes,
            modules: self.modules,
            timed_actions: self.timed_actions,
            last_source_id: self.last_source_id,
            problems: self.problems,
        }
    }
}

/// O2: modules in first-met order, within a module the names in hash order.
fn by_module_in_hash_order(modules: &[String], recipes: Vec<CraftRecipe>) -> Vec<CraftRecipe> {
    let mut slots: Vec<Option<CraftRecipe>> = recipes.into_iter().map(Some).collect();
    let mut ordered = Vec::with_capacity(slots.len());
    for module in modules {
        let indices: Vec<usize> = (0..slots.len())
            .filter(|&i| {
                slots[i]
                    .as_ref()
                    .is_some_and(|r| &r.identity.module == module)
            })
            .collect();
        let names: Vec<String> = indices
            .iter()
            .filter_map(|&i| slots[i].as_ref().map(|r| r.identity.name.clone()))
            .collect();
        for position in in_hash_order(&names) {
            if let Some(recipe) = slots[indices[position]].take() {
                ordered.push(recipe);
            }
        }
    }
    ordered
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod world_tests;
