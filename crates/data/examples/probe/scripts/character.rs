//! Trait and profession lines (spec character-definitions.md C3 to C8; README `trait`, `profession`).

use pz_data::LoadedScripts;
use pz_data::character_definitions::{CharacterDefinition, DefinitionKind};
use pz_data::tables::TranslationTable;

use crate::dump::{flag, number, object_text, text};
use crate::json;

use super::vehicle_text::string_array;
use super::{Props, line, prop};

const TRAIT_KIND: &str = "trait";
const PROFESSION_KIND: &str = "profession";

pub fn lines(loaded: &LoadedScripts, ui_texts: &TranslationTable) -> Vec<String> {
    let characters = &loaded.characters;
    let traits = characters.traits.iter().enumerate();
    let professions = characters.professions.iter().enumerate();
    traits
        .chain(professions)
        .map(|(order, definition)| {
            let kind = match definition.kind {
                DefinitionKind::Trait => TRAIT_KIND,
                DefinitionKind::Profession => PROFESSION_KIND,
            };
            let extra = vec![prop("xpBoosts", boosts(definition))];
            line(
                kind,
                &definition.type_id,
                order,
                props(definition, ui_texts),
                extra,
            )
        })
        .collect()
}

/// C4: `<perk id>=<level>`, sorted.
fn boosts(definition: &CharacterDefinition) -> String {
    let mut texts: Vec<String> = definition
        .xp_boosts
        .iter()
        .map(|(perk, level)| format!("{perk}={level}"))
        .collect();
    texts.sort();
    string_array(texts)
}

fn props(definition: &CharacterDefinition, ui_texts: &TranslationTable) -> Props {
    let label = definition.label(ui_texts);
    let identifiers = |ids: &[String]| {
        let encoded: Vec<String> = ids.iter().map(|id| object_text(id)).collect();
        json::array(&encoded)
    };
    let recipes: Vec<String> = definition.granted_recipes.iter().map(|r| text(r)).collect();
    let mut props = vec![
        prop("getCost", number(f64::from(definition.cost))),
        prop("getGrantedRecipes", json::array(&recipes)),
        prop("getGrantedTraits", identifiers(&definition.granted_traits)),
        prop("getLabel", text(&label)),
        prop("getLeftLabel", text(&label)),
        prop("getRightLabel", text(&definition.right_label())),
        prop("getType", object_text(&definition.type_id)),
        prop("getUIName", text(&label)),
        prop(
            "hasGrantedRecipes",
            flag(!definition.granted_recipes.is_empty()),
        ),
    ];
    props.extend(
        definition
            .description(ui_texts)
            .map(|description| prop("getDescription", text(&description))),
    );
    if definition.kind == DefinitionKind::Trait {
        props.extend(trait_only_props(
            definition,
            identifiers(&definition.mutually_exclusive),
        ));
    }
    props
}

fn trait_only_props(definition: &CharacterDefinition, exclusions: String) -> Props {
    vec![
        prop("getMutuallyExclusiveTraits", exclusions),
        prop(
            "hasMutuallyExclusiveTraits",
            flag(!definition.mutually_exclusive.is_empty()),
        ),
        prop(
            "isDisabledInMultiplayer",
            flag(definition.disabled_in_multiplayer),
        ),
        prop("isFree", flag(definition.is_free)),
    ]
}
