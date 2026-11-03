//! Linking recipes to items at world start and the item values that follow (spec craft-recipes.md O6, U1 to U7,
//! V3).

use std::collections::HashMap;

use crate::items::{ItemCatalog, ItemScript, KeyValue, find_item_key};

use super::RecipeCatalog;
use super::lines::{OutputLine, Resource};
use super::recipe::CraftRecipe;
use super::view::{can_be_researched, output_result_names};

/// The module an unqualified or unknown-module item name is looked up in (V3).
const DEFAULT_MODULE: &str = "Base";
/// Categories whose products do not count as craft products (U4), compared ignoring case.
const NON_PRODUCT_CATEGORIES: [&str; 2] = ["packing", "ammunition"];
/// The category a recipe without one reads as (P2).
pub const DEFAULT_CATEGORY: &str = "Miscellaneous";
/// Keys naming an item's linked items (U6).
const LINKED_LIST_KEY: &str = "clothingitemextra";
const LINKED_TEXT_KEY: &str = "itemaftercleaning";

/// V3: the item an input line or mapper names: `Module.Name`, `Name` for `Base`, and an unknown module prefix
/// finds the `Base` item of that name.
pub fn find_item<'c>(
    items: &'c ItemCatalog,
    modules: &[String],
    name: &str,
) -> Option<&'c ItemScript> {
    if let Some(item) = items.get(name) {
        return Some(item);
    }
    let (module, rest) = name.split_once('.')?;
    if modules.iter().any(|m| m == module) {
        return None;
    }
    items.get(&format!("{DEFAULT_MODULE}.{rest}"))
}

/// The full types of the items carrying each stored tag, in all-items order.
pub fn items_by_tag(items: &ItemCatalog, order: &[String]) -> HashMap<String, Vec<String>> {
    let mut by_tag: HashMap<String, Vec<String>> = HashMap::new();
    for full_type in order {
        let Some(item) = items.get(full_type) else {
            continue;
        };
        if let Some(KeyValue::IdentifierSet(tags)) =
            find_item_key("tags").and_then(|id| item.script_value(id))
        {
            for tag in tags {
                by_tag
                    .entry(tag.clone())
                    .or_default()
                    .push(full_type.clone());
            }
        }
    }
    by_tag
}

/// O6, U1 to U5: links every entity recipe, then every craftRecipe recipe, in list order.
pub fn link_recipes(
    items: &mut ItemCatalog,
    recipes: &RecipeCatalog,
    by_tag: &HashMap<String, Vec<String>>,
) {
    let ordered = recipes.entity_recipes.iter().chain(&recipes.craft_recipes);
    for recipe in ordered {
        for full_type in used_item_entries(items, recipes, recipe, by_tag) {
            if let Some(item) = items.get_exact_mut(&full_type) {
                item.recipe_values
                    .used_in
                    .push(recipe.identity.name.clone());
                item.recipe_values.used_in_build |= recipe.from_entity;
            }
        }
        for output in recipe
            .outputs
            .iter()
            .filter(|o| o.resource == Resource::Item)
        {
            mark_products(items, recipes, recipe, output);
        }
    }
}

/// U1: one entry per listed name that finds an item and per listed tag an item carries; inputs accepting any
/// item, and fluid and energy lines, add nothing.
fn used_item_entries(
    items: &ItemCatalog,
    recipes: &RecipeCatalog,
    recipe: &CraftRecipe,
    by_tag: &HashMap<String, Vec<String>>,
) -> Vec<String> {
    let mut entries = Vec::new();
    for line in &recipe.inputs {
        if line.resource != Resource::Item || line.accepts_any_item() {
            continue;
        }
        for name in &line.names {
            if let Some(item) = find_item(items, &recipes.modules, name) {
                entries.push(item.full_type());
            }
        }
        for tag in &line.tags {
            entries.extend(by_tag.get(tag).into_iter().flatten().cloned());
        }
    }
    entries
}

/// U4 and U5 step 2 for one output line.
fn mark_products(
    items: &mut ItemCatalog,
    recipes: &RecipeCatalog,
    recipe: &CraftRecipe,
    output: &OutputLine,
) {
    let category = recipe
        .category
        .as_deref()
        .unwrap_or(DEFAULT_CATEGORY)
        .to_lowercase();
    let counts_as_product = !NON_PRODUCT_CATEGORIES.contains(&category.as_str());
    let researchable = can_be_researched(recipe);
    let made: Vec<String> = output_result_names(recipe, output)
        .iter()
        .filter_map(|name| find_item(items, &recipes.modules, name).map(ItemScript::full_type))
        .collect();
    for full_type in made {
        let Some(item) = items.get_exact_mut(&full_type) else {
            continue;
        };
        item.recipe_values.product |= counts_as_product;
        let list = &mut item.recipe_values.researchable;
        if researchable && !list.contains(&recipe.identity.name) {
            list.push(recipe.identity.name.clone());
        }
    }
}

/// U6: the first reads of `getResearchableRecipes` and `isCraftRecipeProduct`, in the order Lua makes them
/// (`read_order`, full types), take over the linked items' values as they stand at that moment.
pub fn resolve_linked_items(
    items: &mut ItemCatalog,
    recipes: &RecipeCatalog,
    read_order: &[String],
) {
    for full_type in read_order {
        let linked = linked_items(items, recipes, full_type);
        let snapshots: Vec<(Vec<String>, bool)> = linked
            .iter()
            .filter_map(|l| items.get(l))
            .map(|l| {
                (
                    l.recipe_values.researchable.clone(),
                    l.recipe_values.product,
                )
            })
            .collect();
        let Some(item) = items.get_exact_mut(full_type) else {
            continue;
        };
        let values = &mut item.recipe_values;
        if !values.researchable_read {
            values.researchable_read = true;
            for name in snapshots.iter().flat_map(|(list, _)| list) {
                if !values.researchable.contains(name)
                    && !recipes.names_unresearchable_craft_recipe(name)
                {
                    values.researchable.push(name.clone());
                }
            }
        }
        if !values.product_read {
            values.product_read = true;
            values.product |= snapshots.iter().any(|(_, product)| *product);
        }
    }
}

/// U6: the items named by `ClothingItemExtra` and `ItemAfterCleaning` that exist.
fn linked_items(items: &ItemCatalog, recipes: &RecipeCatalog, full_type: &str) -> Vec<String> {
    let Some(item) = items.get(full_type) else {
        return Vec::new();
    };
    let mut names: Vec<&str> = Vec::new();
    if let Some(KeyValue::List(list)) =
        find_item_key(LINKED_LIST_KEY).and_then(|id| item.script_value(id))
    {
        names.extend(list.iter().map(String::as_str));
    }
    if let Some(KeyValue::Text(text)) =
        find_item_key(LINKED_TEXT_KEY).and_then(|id| item.script_value(id))
    {
        names.push(text);
    }
    names
        .into_iter()
        .filter_map(|name| find_item(items, &recipes.modules, name).map(ItemScript::full_type))
        .collect()
}
