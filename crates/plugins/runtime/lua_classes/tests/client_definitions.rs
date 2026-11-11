//! The trait and profession definitions through Lua (spec/data/character-definitions.md C5 to C8, C10): the lists in creation order, the
//! names and costs, the experience boosts as a map of whole numbers, the exclusions a granted trait closes, and the descriptions the Lua
//! rewrites. The definitions are made here; no game files are needed.

use std::cell::RefCell;
use std::rc::Rc;

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_data::tables::TranslationTable;
use pz_data_characters::character_definitions::{
	CharacterCatalog, CharacterDefinition, DefinitionKind,
};
use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_classes::sim_api::{CellLayout, OptionBook, SimApi, SimInputs, install_sim_api};
use pz_lua_classes::support::client::definition_book::DefinitionBook;

struct Fixture {
	lua: Lua,
}

fn trait_definition(
	type_id: &str,
	name_key: &str,
	cost: i32,
) -> CharacterDefinition {
	let mut definition = CharacterDefinition::new(DefinitionKind::Trait, type_id);
	definition.ui_name_key = Some(name_key.to_owned());
	definition.cost = cost;
	definition
}

fn catalog() -> CharacterCatalog {
	let mut crafty = trait_definition("base:crafty", "UI_trait_Crafty", 4);
	crafty.ui_description_key = Some("UI_trait_CraftyDesc".to_owned());
	crafty.xp_boosts.insert("Cooking".to_owned(), 2);
	crafty.granted_traits.push("base:slowlearner".to_owned());
	crafty.mutually_exclusive.push("base:organized".to_owned());
	let slow = trait_definition("base:slowlearner", "UI_trait_SlowLearner", -6);
	let organized = trait_definition("base:organized", "UI_trait_Organized", 0);
	let mut chef = CharacterDefinition::new(DefinitionKind::Profession, "base:chef");
	chef.ui_name_key = Some("UI_prof_Chef".to_owned());
	chef.cost = 2;
	chef.xp_boosts.insert("Cooking".to_owned(), 3);
	chef.xp_boosts.insert("Fitness".to_owned(), 1);
	CharacterCatalog {
		traits: vec![crafty, slow, organized],
		professions: vec![chef],
		problems: Vec::new(),
	}
}

fn texts() -> TranslationTable {
	TranslationTable::from_json(
		r#"{"UI_trait_Crafty": "Crafty", "UI_trait_CraftyDesc": "Builds<br>things", "UI_trait_SlowLearner": "Slow Learner",
		"UI_trait_Organized": "Organized", "UI_prof_Chef": "Chef"}"#,
	)
}

fn fixture() -> Fixture {
	let world = Rc::new(RefCell::new(CharacterHost::new(1, HostSetup::default())));
	let inputs = SimInputs {
		options: OptionBook::default(),
		professions: Vec::new(),
		cell: CellLayout {
			room_from: (0, 0),
			room_to: (0, 0),
		},
	};
	let lua = Lua::new(LuaOptions::default()).expect("the VM starts");
	let api: SimApi = install_sim_api(&lua, world, inputs).expect("the API installs");
	api.host().client().definitions.replace(DefinitionBook::from_catalog(catalog(), &texts()));
	Fixture {
		lua,
	}
}

impl Fixture {
	fn text(
		&self,
		source: &str,
	) -> String {
		let values = self.lua.eval(source, "=definitions").unwrap_or_else(|e| panic!("{e}"));
		values.first().and_then(Value::as_text).expect("a text")
	}
}

#[test]
fn the_lists_follow_the_creation_order_and_a_definition_answers_for_its_type() {
	let f = fixture();
	assert_eq!(f.text("return tostring(CharacterTraitDefinition.getTraits():size())"), "3");
	assert_eq!(
		f.text("local t = CharacterTraitDefinition.getTraits() return tostring(t:get(0):getType() == CharacterTrait.CRAFTY) .. tostring(t:get(1):getType() == CharacterTrait.SLOW_LEARNER)"),
		"truetrue"
	);
	assert_eq!(
		f.text("return tostring(CharacterProfessionDefinition.getProfessions():get(0):getType())"),
		"base:chef"
	);
}

#[test]
fn names_costs_and_the_right_label_come_from_the_scripts_and_the_translations() {
	let f = fixture();
	let definition = "local d = CharacterTraitDefinition.getTraits():get(0) ";
	assert_eq!(f.text(&format!("{definition} return d:getUIName() .. '|' .. d:getLabel() .. '|' .. d:getRightLabel() .. '|' .. d:getCost()")), "Crafty|Crafty|-4|4");
	assert_eq!(f.text("return CharacterTraitDefinition.getTraits():get(1):getRightLabel()"), "+6");
	assert_eq!(f.text("return CharacterTraitDefinition.getTraits():get(2):getRightLabel()"), "");
	assert_eq!(
		f.text("return CharacterTraitDefinition.getTraits():get(0):getDescription()"),
		"Builds\nthings"
	);
}

#[test]
fn the_lua_can_rewrite_a_description() {
	let f = fixture();
	assert_eq!(
		f.text("local d = CharacterTraitDefinition.getTraits():get(0) d:setDescription('New text') return d:getDescription()"),
		"New text"
	);
}

#[test]
fn boosts_are_a_map_of_skills_to_whole_numbers_that_becomes_a_table() {
	let f = fixture();
	let boosts = "local d = CharacterProfessionDefinition.getProfessions():get(0) local t = transformIntoKahluaTable(d:getXpBoosts()) ";
	assert_eq!(
		f.text(&format!(
			"{boosts} return tostring(t[Perks.Cooking]:intValue()) .. tostring(t[Perks.Fitness])"
		)),
		"31"
	);
	assert_eq!(f.text("local d = CharacterProfessionDefinition.getProfessions():get(0) return tostring(d:getXpBoosts():size())"), "2");
}

#[test]
fn the_exclusions_a_script_lists_are_kept_and_answer_is_mutually_exclusive() {
	let f = fixture();
	// The exclusion the script lists is kept, and granting a trait adds nothing when the creation order closes no other.
	assert_eq!(
		f.text("local d = CharacterTraitDefinition.getTraits():get(0) return tostring(d:getMutuallyExclusiveTraits():size()) .. tostring(d:isMutuallyExclusive(CharacterTraitDefinition.getTraits():get(2)))"),
		"1true"
	);
}

#[test]
fn a_definition_is_found_by_its_type_and_the_lua_can_add_a_boost() {
	let f = fixture();
	assert_eq!(
		f.text("local d = CharacterProfessionDefinition.getCharacterProfessionDefinition(CharacterProfessionDefinition.getProfessions():get(0):getType()) d:addXPBoost(Perks.Aiming, 2) return tostring(d:getXpBoosts():size())"),
		"3"
	);
}
