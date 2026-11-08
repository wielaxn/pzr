//! Trait and profession lines (spec character-definitions.md C3 to C8; README `trait`, `profession`).

use pz_content::LoadedScripts;
use pz_data::tables::TranslationTable;
use pz_data_characters::character_definitions::{CharacterDefinition, DefinitionKind};

use crate::dump::{flag, number, object_text, text};
use pz_probe_kit::ordered::Json;

use super::moved_rules::MovedRules;
use super::vehicle_text::string_array;
use super::{Props, line, prop};

const TRAIT_KIND: &str = "trait";
const PROFESSION_KIND: &str = "profession";

pub fn lines(
	loaded: &LoadedScripts,
	ui_texts: &TranslationTable,
	rules: &MovedRules,
) -> Vec<String> {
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
				props(definition, ui_texts, rules),
				extra,
			)
		})
		.collect()
}

/// C4: `<perk id>=<level>`, sorted.
fn boosts(definition: &CharacterDefinition) -> Json {
	let mut texts: Vec<String> = definition
		.xp_boosts
		.iter()
		.map(|(perk, level)| format!("{perk}={level}"))
		.collect();
	texts.sort();
	string_array(texts)
}

fn props(
	definition: &CharacterDefinition,
	ui_texts: &TranslationTable,
	rules: &MovedRules,
) -> Props {
	let label = definition.label(ui_texts);
	let recipes: Vec<Json> = definition.granted_recipes.iter().map(|r| text(r)).collect();
	let mut props = vec![
		prop("getCost", number(f64::from(definition.cost))),
		prop("getGrantedRecipes", Json::array(recipes)),
		prop(
			"getGrantedTraits",
			identifier_array(&definition.granted_traits),
		),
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
			rules.exclusions_of(&definition.type_id),
		));
	}
	props
}

fn identifier_array(ids: &[String]) -> Json {
	let encoded: Vec<Json> = ids.iter().map(|id| object_text(id)).collect();
	Json::array(encoded)
}

/// The getters only a trait has; `exclusions` are the traits it excludes after the exclusion rule.
fn trait_only_props(definition: &CharacterDefinition, exclusions: &[String]) -> Props {
	vec![
		prop("getMutuallyExclusiveTraits", identifier_array(exclusions)),
		prop("hasMutuallyExclusiveTraits", flag(!exclusions.is_empty())),
		prop(
			"isDisabledInMultiplayer",
			flag(definition.disabled_in_multiplayer),
		),
		prop("isFree", flag(definition.is_free)),
	]
}
