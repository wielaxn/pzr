//! Evolved recipe lines (spec evolved-recipes.md V1, V2, K1; README `evolved_recipe`).

use pz_data::LoadedScripts;
use pz_data::evolved_recipes::{EvolvedRecipe, EvolvedRecipeCatalog};
use pz_data::tables::TranslationTable;

use crate::dump::{flag, nested, number, object_text, text};
use crate::json;

use super::{Props, identity_props, line, optional_text, prop};

const KIND: &str = "evolved_recipe";
const OBJECT_TYPE: &str = "EvolvedRecipe";
const ITEM_ENTRY_CLASS: &str = "zombie.scripting.objects.ItemRecipe";
/// How Lua prints an item entry inside the item map, and the map's shape.
const ITEM_ENTRY_TEXT: &str = "zombie.scripting.objects.ItemRecipe@ADDR";
const RECIPE_LIST_SEPARATOR: &str = ";";

pub fn lines(loaded: &LoadedScripts, recipe_names: &TranslationTable) -> Vec<String> {
    let catalog = &loaded.evolved_recipes;
    catalog
        .recipes
        .iter()
        .enumerate()
        .map(|(order, recipe)| {
            let name = &recipe.identity.name;
            line(
                KIND,
                name,
                order,
                props(recipe, recipe_names),
                extra(recipe, catalog),
            )
        })
        .collect()
}

fn props(recipe: &EvolvedRecipe, recipe_names: &TranslationTable) -> Props {
    let mut props = identity_props(&recipe.identity, OBJECT_TYPE);
    props.extend([
        prop("getItemsList", object_text(&items_list_text(recipe))),
        prop("getMaxItems", number(f64::from(recipe.max_items))),
        prop("getMinimumWater", number(f64::from(recipe.minimum_water))),
        prop("getName", text(recipe.display_name(recipe_names))),
        prop("getOriginalname", text(recipe.original_name())),
        prop("getUntranslatedName", text(recipe.block_name())),
        prop("getPossibleItems", possible_items(recipe)),
        prop("isAllowFrozenItem", flag(recipe.allow_frozen)),
        prop("isCookable", flag(recipe.cookable)),
        prop("isHidden", flag(recipe.hidden)),
    ]);
    props.extend(optional_text("getBaseItem", recipe.base_item.as_deref()));
    props.extend(optional_text(
        "getFullResultItem",
        recipe.result_item.as_deref(),
    ));
    props.extend(optional_text("getResultItem", recipe.result_item_name()));
    props.extend(optional_text(
        "getAddIngredientSound",
        recipe.add_ingredient_sound.as_deref(),
    ));
    props
}

/// The item map as Lua prints it: names in list order.
fn items_list_text(recipe: &EvolvedRecipe) -> String {
    let entries: Vec<String> = recipe
        .items
        .iter()
        .map(|item| format!("{}={ITEM_ENTRY_TEXT}", item.name))
        .collect();
    format!("{{{}}}", entries.join(", "))
}

fn possible_items(recipe: &EvolvedRecipe) -> String {
    let entries: Vec<String> = recipe
        .items
        .iter()
        .map(|item| {
            let props = vec![
                prop("getFullType", text(&item.full_type())),
                prop("getName", text(&item.name)),
                prop("getUse", number(f64::from(item.use_amount))),
            ];
            nested(ITEM_ENTRY_CLASS, props)
        })
        .collect();
    json::array(&entries)
}

fn extra(recipe: &EvolvedRecipe, catalog: &EvolvedRecipeCatalog) -> Props {
    vec![
        prop("items", item_texts(recipe)),
        prop("lookup", lookup(recipe, catalog)),
    ]
}

/// `<item full type>|<use>|<1 when marked cooked>`.
fn item_texts(recipe: &EvolvedRecipe) -> String {
    let texts: Vec<String> = recipe
        .items
        .iter()
        .map(|item| {
            let cooked = u8::from(item.cooked);
            json::string(&format!(
                "{}|{}|{cooked}",
                item.full_type(),
                item.use_amount
            ))
        })
        .collect();
    json::array(&texts)
}

/// K1: the recipe names offered for a fresh item of the recipe's base and of its result item, uncooked and cooked.
fn lookup(recipe: &EvolvedRecipe, catalog: &EvolvedRecipeCatalog) -> String {
    let offered = |item: &Option<String>, cooked: bool| {
        let names: Vec<&str> = item
            .as_deref()
            .map(|full_type| catalog.offered_for(full_type, cooked))
            .unwrap_or_default()
            .iter()
            .map(|r| r.identity.name.as_str())
            .collect();
        json::string(&names.join(RECIPE_LIST_SEPARATOR))
    };
    json::object(&[
        ("base".to_owned(), offered(&recipe.base_item, false)),
        ("base_cooked".to_owned(), offered(&recipe.base_item, true)),
        ("result".to_owned(), offered(&recipe.result_item, false)),
        (
            "result_cooked".to_owned(),
            offered(&recipe.result_item, true),
        ),
    ])
}
