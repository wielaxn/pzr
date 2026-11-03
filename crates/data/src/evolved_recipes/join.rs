//! Items join the recipes they name (spec evolved-recipes.md L1 to L9, O-E2).

use crate::hashing::in_hash_order;
use crate::items::{
    EvolvedRecipeEntry, ItemCatalog, ItemScript, PropertyValue, parse_evolved_recipe_entry,
};

use super::recipe::{EvolvedRecipe, JoinedItem};

/// L5: the module an entry's plain recipe name is looked up in.
const DEFAULT_MODULE: &str = "Base";
const EVOLVED_RECIPE_KEY: &str = "EvolvedRecipe";

/// An item that names a recipe or template no recipe has (L8): the world cannot start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingRecipe {
    pub item_full_type: String,
    pub recipe_key: String,
}

/// L5 to L7, L9: puts every item of `item_order` (full types in the all-items order) into the recipes its entries
/// reach, then lists each recipe's items in hash order (O-E2). Entries that reach no recipe are returned (L8).
pub fn join_items(
    recipes: &mut [EvolvedRecipe],
    items: &ItemCatalog,
    item_order: &[String],
) -> Vec<MissingRecipe> {
    let mut missing = Vec::new();
    for full_type in item_order {
        let Some(item) = items.get(full_type) else {
            continue;
        };
        for entry in entries_in_put_order(item) {
            let reached = recipes_reached_by(recipes, &entry.recipe_key);
            if reached.is_empty() {
                missing.push(MissingRecipe {
                    item_full_type: full_type.clone(),
                    recipe_key: entry.recipe_key.clone(),
                });
            }
            for index in reached {
                put_item(&mut recipes[index], item, &entry);
            }
        }
    }
    recipes.iter_mut().for_each(list_items_in_hash_order);
    missing
}

/// The item's entries: L4 a repeated key keeps one entry with the later values; L7 the keys are put in hash order.
fn entries_in_put_order(item: &ItemScript) -> Vec<EvolvedRecipeEntry> {
    let Some(PropertyValue::List(elements)) = item.property_of_key(EVOLVED_RECIPE_KEY) else {
        return Vec::new();
    };
    let mut entries: Vec<EvolvedRecipeEntry> = Vec::new();
    for entry in elements
        .iter()
        .filter_map(|e| parse_evolved_recipe_entry(e))
    {
        match entries
            .iter_mut()
            .find(|e| e.recipe_key == entry.recipe_key)
        {
            Some(earlier) => *earlier = entry,
            None => entries.push(entry),
        }
    }
    let keys: Vec<&str> = entries.iter().map(|e| e.recipe_key.as_str()).collect();
    in_hash_order(&keys)
        .into_iter()
        .map(|i| entries[i].clone())
        .collect()
}

/// L5: the recipes (by index) an entry key reaches: by name, and by template ignoring case.
fn recipes_reached_by(recipes: &[EvolvedRecipe], key: &str) -> Vec<usize> {
    (0..recipes.len())
        .filter(|&i| {
            let recipe = &recipes[i];
            let by_name = recipe.identity.full_name() == key
                || (recipe.identity.module == DEFAULT_MODULE && recipe.identity.name == key);
            by_name || recipe.template_name().eq_ignore_ascii_case(key)
        })
        .collect()
}

/// L6: one entry per item name; an item of the same name replaces the earlier one in its place.
fn put_item(recipe: &mut EvolvedRecipe, item: &ItemScript, entry: &EvolvedRecipeEntry) {
    let joined = JoinedItem {
        module: item.module().to_owned(),
        name: item.name().to_owned(),
        use_amount: entry.use_amount,
        cooked: entry.cooked,
    };
    match recipe.items.iter_mut().find(|j| j.name == joined.name) {
        Some(earlier) => *earlier = joined,
        None => recipe.items.push(joined),
    }
}

/// O-E2: hash order of the item names, N the number of joined items; one bucket keeps the order put.
fn list_items_in_hash_order(recipe: &mut EvolvedRecipe) {
    let names: Vec<&str> = recipe.items.iter().map(|j| j.name.as_str()).collect();
    let order = in_hash_order(&names);
    let mut waiting: Vec<Option<JoinedItem>> = std::mem::take(&mut recipe.items)
        .into_iter()
        .map(Some)
        .collect();
    recipe.items = order
        .into_iter()
        .filter_map(|i| waiting[i].take())
        .collect();
}
