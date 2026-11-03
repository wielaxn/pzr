//! The dump properties of one item: identity, key-set values, derived values and registration
//! (spec item-scripts.md P1 to P3, item-derived-properties.md).

use std::collections::BTreeMap;

use pz_data::items::{ItemScript, PropertyValue, find_item_key};
use pz_data::script::BASE_GAME_SOURCE_ID;
use pz_items::loot::{ignores_zombie_density, loot_flags, loot_type};
use pz_items::use_rules::{
    disappears_on_use, discomfort_modifier, is_spice, max_skill_level_trained, skill_level_trained,
};

use super::components::{component_list, vehicle_part_models};
use super::getters::KEY_GETTERS;
use super::inputs::ItemInputs;
use crate::json;

/// Getters whose values are identifier objects rather than strings in Lua (encoded `o:`), from the golden
/// `items_dump`.
const IDENTIFIER_GETTERS: [&str; 6] = [
    "getAmmoType",
    "getBodyLocation",
    "getBloodClothingType",
    "getItemType",
    "getMuzzleFlashModelKey",
    "getOtherHandRequire",
];

/// Getters that show another getter's value: the colour channels repeat the colour components (equal on every
/// item of the golden `items_dump`).
const ALIASED_GETTERS: [(&str, &str); 3] = [
    ("getR", "colorred"),
    ("getG", "colorgreen"),
    ("getB", "colorblue"),
];

/// Values that no script key sets and that are the same on every item of the golden `items_dump` (spec rule
/// P2: defaulted properties), encoded as the dump encodes them. `getObsolete`, `isEnabled` and `isDebugOnly`
/// are constant because items with the other value are not registered (item-scripts.md "Item blocks").
const MEASURED_CONSTANTS: [(&str, &str); 12] = [
    ("getNumSpawned", "n:0"),
    ("getObsolete", "b:false"),
    ("getOtherCharacterVolumeBoost", "n:0"),
    ("getPalettesStart", "s:"),
    ("getPoisonDetectionLevel", "n:0"),
    ("getScriptObjectType", "o:Item"),
    ("getStrainModifier", "n:1"),
    ("getTemperature", "n:0"),
    ("getWeightWet", "n:0"),
    ("isDebugOnly", "b:false"),
    ("isEnabled", "b:true"),
    ("isShareEndurance", "b:false"),
];

/// N5: the debug display name of every item without a user-interface component.
const DISPLAY_NAME_DEBUG: &str = "EC_Entity_DisplayName_Default";
/// Text sources each definition contributes to the loaded body count (rule M7: two per definition).
const BODY_COUNT_PER_DEFINITION: u32 = 2;

type Props = BTreeMap<String, String>;

fn tagged(tag: &str, body: &str) -> String {
    json::string(&format!("{tag}{body}"))
}

fn flag(value: bool) -> String {
    tagged("b:", &value.to_string())
}

fn number(value: f64) -> String {
    tagged("n:", &value.to_string())
}

/// Every property the engine produces for an item, by getter name.
pub fn item_props(item: &ItemScript, inputs: &ItemInputs) -> Vec<(String, String)> {
    let mut props = Props::new();
    add_key_props(&mut props, item);
    add_identity(&mut props, item, inputs);
    add_loot(&mut props, item);
    add_other_derived(&mut props, item, inputs);
    for (getter, value) in MEASURED_CONSTANTS {
        props.insert(getter.to_owned(), json::string(value));
    }
    props.into_iter().collect()
}

/// P1: each key's property, then the colour aliases.
fn add_key_props(props: &mut Props, item: &ItemScript) {
    for &(key, getter) in &KEY_GETTERS {
        if let Some(value) = encoded_property(item, key, getter) {
            props.insert(getter.to_owned(), value);
        }
    }
    for (getter, key) in ALIASED_GETTERS {
        if let Some(value) = encoded_property(item, key, getter) {
            props.insert(getter.to_owned(), value);
        }
    }
}

/// P2 identity group, M7, R1, R3, N1, N5.
fn add_identity(props: &mut Props, item: &ItemScript, inputs: &ItemInputs) {
    let full_type = item.full_type();
    let texts = [
        ("getFullName", full_type.as_str()),
        ("getScriptObjectFullType", &full_type),
        ("getName", item.name()),
        ("getScriptObjectName", item.name()),
        ("getModuleName", item.module()),
        ("getFileName", item.file_name()),
        ("getModID", item.source_id()),
        ("getDisplayNameDebug", DISPLAY_NAME_DEBUG),
    ];
    for (getter, text) in texts {
        props.insert(getter.to_owned(), tagged("s:", text));
    }
    let display_name = inputs
        .names
        .display_name(&full_type, item.display_name_key());
    props.insert("getDisplayName".to_owned(), tagged("s:", &display_name));
    let body_count = item.definition_count() * BODY_COUNT_PER_DEFINITION;
    props.insert(
        "getLoadedScriptBodyCount".to_owned(),
        number(f64::from(body_count)),
    );
    props.insert(
        "getExistsAsVanilla".to_owned(),
        flag(item.source_id() == BASE_GAME_SOURCE_ID),
    );
    props.insert(
        "getRegistry_id".to_owned(),
        number(f64::from(item.registry_id())),
    );
    props.insert(
        "getScriptVersion".to_owned(),
        number(item.script_version() as f64),
    );
}

/// D1 to D9, D11.
fn add_loot(props: &mut Props, item: &ItemScript) {
    let flags = loot_flags(item);
    let values = [
        ("isMementoLoot", flags.memento),
        ("isCookwareLoot", flags.cookware),
        ("isMaterialLoot", flags.material),
        ("isFarmingLoot", flags.farming),
        ("isToolLoot", flags.tool),
        ("isSurvivalGearLoot", flags.survival_gear),
        ("isMedicalLoot", flags.medical),
        ("isMechanicsLoot", flags.mechanics),
        ("ignoreZombieDensity", ignores_zombie_density(item)),
    ];
    for (getter, value) in values {
        props.insert(getter.to_owned(), flag(value));
    }
    props.insert("getLootType".to_owned(), tagged("s:", loot_type(item)));
}

/// D12 to D20, C1, M5a and the key part of the researchable recipes.
fn add_other_derived(props: &mut Props, item: &ItemScript, inputs: &ItemInputs) {
    props.insert("isSpice".to_owned(), flag(is_spice(item)));
    props.insert("isDisappearOnUse".to_owned(), flag(disappears_on_use(item)));
    props.insert("isKeepOnDeplete".to_owned(), flag(!disappears_on_use(item)));
    props.insert(
        "getLevelSkillTrained".to_owned(),
        number(f64::from(skill_level_trained(item))),
    );
    props.insert(
        "getMaxLevelTrained".to_owned(),
        number(f64::from(max_skill_level_trained(item))),
    );
    let discomfort = discomfort_modifier(item, inputs.discomfort_factor);
    props.insert(
        "getDiscomfortModifier".to_owned(),
        number(f64::from(discomfort)),
    );
    if let Some(model) = item.static_model_exception() {
        props.insert("getStaticModelException".to_owned(), tagged("s:", model));
    }
    if let Some(asset) = item
        .clothing_item()
        .and_then(|c| inputs.clothing.asset_for(c))
    {
        let text = format!("ClothingItem{{ Name:{}, GUID:{}}}", asset.name, asset.guid);
        props.insert("getClothingItemAsset".to_owned(), tagged("o:", &text));
    }
    if let Some(models) = vehicle_part_models(item) {
        props.insert("getVehiclePartModels".to_owned(), models);
    }
    props.insert("getComponentScripts".to_owned(), component_list(item));
    props.insert(
        "hasComponents".to_owned(),
        flag(!item.components().is_empty()),
    );
    let palettes = format!("[{}]", item.palette_choices().join(", "));
    props.insert("getPaletteChoices".to_owned(), tagged("o:", &palettes));
    // Craft recipes fill these at world start (craft-recipes.md U1 to U7).
    props.extend(crate::items::recipe_value_props(item.recipe_values()));
}

fn encoded_property(item: &ItemScript, key: &str, getter: &str) -> Option<String> {
    let value = item.property(find_item_key(key)?)?;
    let prefix = if IDENTIFIER_GETTERS.contains(&getter) {
        "o:"
    } else {
        "s:"
    };
    Some(encode(&value, prefix))
}

fn encode(value: &PropertyValue<'_>, text_prefix: &str) -> String {
    match value {
        PropertyValue::Boolean(b) => flag(*b),
        PropertyValue::Integer(i) => tagged("n:", &i.to_string()),
        PropertyValue::Number(n) => number(*n),
        PropertyValue::Text(t) => tagged(text_prefix, t),
        PropertyValue::Identifier(id) => tagged("o:", id),
        PropertyValue::List(list) => json::array(
            &list
                .iter()
                .map(|e| tagged(text_prefix, e))
                .collect::<Vec<_>>(),
        ),
        PropertyValue::IdentifierSet(set) => {
            let elements: Vec<String> = set.iter().map(|e| tagged("o:", e)).collect();
            json::object(&[("set".to_owned(), json::array(&elements))])
        }
    }
}
