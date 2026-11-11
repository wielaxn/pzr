//! Trait and profession rules on invented scripts (spec character-definitions.md; invented values with real
//! registered identifiers, since a script can only describe a type the game registers).

use crate::character_definitions::{CharacterCatalog, CharacterReader};
use crate::character_definitions::{CharacterDefinition, DefinitionKind};
use pz_data::tables::TranslationTable;
use pz_data::test_support::read_modules;

/// Reads the invented files with this kind's reader alone.
fn load(files: &[(&str, &str)]) -> CharacterCatalog {
	let mut reader = CharacterReader::default();
	read_modules(files, |module, origin| reader.read_module(module, origin));
	reader.finish()
}

fn characters(text: &str) -> CharacterCatalog {
	load(&[("c.txt", &format!("module Base {{ {text} }}"))])
}

fn the_trait<'l>(loaded: &'l CharacterCatalog, type_id: &str) -> Option<&'l CharacterDefinition> {
	loaded.trait_of_type(type_id)
}

fn texts() -> TranslationTable {
	TranslationTable::from_json(
		r#"{"UI_name": "Name", "UI_desc": "First<br>Second<BR>Third", "UI_plain": "Plain"}"#,
	)
}

#[test]
fn a_trait_block_sets_its_values() {
	let loaded = characters(
		"character_trait_definition base:slowlearner { CharacterTrait = base:slowlearner, UIName = UI_name, \
         UIDescription = UI_desc, Cost = -6, IsProfessionTrait = TRUE, DisabledInMultiplayer = true, \
         GrantedRecipes = A; B ;C, MutuallyExclusiveTraits = base:fastlearner;SlowReader, }",
	);
	let t = the_trait(&loaded, "base:slowlearner").unwrap();
	assert_eq!(
		(t.cost, t.is_free, t.disabled_in_multiplayer),
		(-6, true, true)
	);
	assert_eq!(t.granted_recipes, vec!["A", " B ", "C"]);
	assert_eq!(
		t.mutually_exclusive,
		vec!["base:fastlearner", "base:slowreader"]
	);
	let texts = texts();
	assert_eq!(t.label(&texts), "Name");
	assert_eq!(
		t.description(&texts).as_deref(),
		Some("First\nSecond\nThird")
	);
	assert_eq!(t.right_label(), "+6");
}

#[test]
fn right_labels_follow_the_sign_of_the_cost() {
	let loaded = characters(
		"character_trait_definition a { CharacterTrait = base:fit, Cost = 4, } \
         character_trait_definition b { CharacterTrait = base:unfit, Cost = 0, } \
         character_trait_definition c { CharacterTrait = base:strong, Cost = -12, }",
	);
	let label = |t: &str| the_trait(&loaded, t).unwrap().right_label();
	assert_eq!(
		(
			label("base:fit").as_str(),
			label("base:unfit").as_str(),
			label("base:strong").as_str()
		),
		("-4", "", "+12")
	);
}

#[test]
fn keys_ignore_case_and_unknown_or_empty_entries_are_ignored() {
	let loaded = characters(
		"character_trait_definition a { CHARACTERTRAIT = base:fit, cost = 3, Bogus = 1, UIName = , = 5, Junk, COST = 5, }",
	);
	let t = the_trait(&loaded, "base:fit").unwrap();
	assert_eq!((t.cost, t.ui_name_key.clone()), (5, None));
}

#[test]
fn a_cost_that_is_not_an_integer_or_an_unregistered_type_creates_nothing() {
	let loaded = characters(
		"character_trait_definition a { CharacterTrait = base:fit, Cost = 2.5, } \
         character_trait_definition b { CharacterTrait = base:notatrait, } \
         character_trait_definition c { Cost = 1, } \
         character_trait_definition d { CharacterTrait = base:unfit, } \
         character_profession_definition e { CharacterProfession = base:fit, }",
	);
	assert_eq!(loaded.traits.len(), 1);
	assert_eq!(loaded.traits[0].type_id, "base:unfit");
	assert!(loaded.professions.is_empty());
	assert_eq!(loaded.problems.len(), 4);
}

#[test]
fn identifiers_are_lowercased_and_given_the_base_namespace() {
	let loaded = characters(
		"character_trait_definition a { CharacterTrait = Fit, } character_trait_definition b { CharacterTrait = BASE:Out Of Shape, }",
	);
	assert!(the_trait(&loaded, "base:fit").is_some());
	assert!(the_trait(&loaded, "base:out of shape").is_some());
}

#[test]
fn boosts_accumulate_and_a_later_piece_for_a_perk_replaces_the_earlier() {
	let loaded = characters(
		"character_trait_definition a { CharacterTrait = base:fit, XPBoosts = Cooking=2;Woodwork=1, XPBoosts = Cooking=3;Fitness=x;Bogus=4;NoEquals;Aiming = 2 , }",
	);
	let boosts = &the_trait(&loaded, "base:fit").unwrap().xp_boosts;
	let list: Vec<_> = boosts.iter().map(|(p, l)| (p.as_str(), *l)).collect();
	assert_eq!(
		list,
		vec![
			("Aiming", 2),
			("Cooking", 3),
			("Fitness", 1),
			("Woodwork", 1)
		]
	);
}

#[test]
fn descriptions_before_the_lua_rewrite() {
	let loaded = characters(
		"character_trait_definition a { CharacterTrait = base:fit, } \
         character_trait_definition b { CharacterTrait = base:unfit, UIDescription = UI_missing, UIName = Raw, } \
         character_profession_definition c { CharacterProfession = base:doctor, } \
         character_profession_definition d { CharacterProfession = base:nurse, UIDescription = UI_plain, }",
	);
	let texts = texts();
	assert_eq!(
		the_trait(&loaded, "base:fit").unwrap().description(&texts),
		None
	);
	let b = the_trait(&loaded, "base:unfit").unwrap();
	assert_eq!(b.description(&texts).as_deref(), Some("UI_missing"));
	assert_eq!(b.label(&texts), "Raw");
	let professions = &loaded.professions;
	let find = |t: &str| professions.iter().find(|p| p.type_id == t).unwrap();
	assert_eq!(find("base:doctor").description(&texts).as_deref(), Some(""));
	assert_eq!(
		find("base:nurse").description(&texts).as_deref(),
		Some("Plain")
	);
	assert_eq!(find("base:nurse").kind, DefinitionKind::Profession);
}

#[test]
fn a_type_defined_twice_keeps_its_first_position_and_the_later_definition_wins() {
	let loaded = characters(
		"character_trait_definition one { CharacterTrait = base:fit, Cost = 1, } \
         character_trait_definition two { CharacterTrait = base:fit, Cost = 2, } \
         character_trait_definition three { CharacterTrait = base:unfit, }",
	);
	assert_eq!(loaded.traits.len(), 2);
	assert_eq!(the_trait(&loaded, "base:fit").unwrap().cost, 2);
}

#[test]
fn malformed_character_text_never_panics() {
	for text in [
		"character_trait_definition",
		"character_trait_definition { }",
		"character_trait_definition a { CharacterTrait = , Cost = , XPBoosts = =;=;;, }",
		"character_profession_definition a { GrantedTraits = ;;;, GrantedRecipes = ;, XPBoosts = Cooking, }",
		"character_trait_definition \u{1F680} { CharacterTrait = \u{e9}, XPBoosts = \u{e9}=\u{e9}, }",
	] {
		let _ = characters(text);
	}
}

#[test]
fn the_picture_is_the_texture_of_a_trait_and_the_icon_of_a_profession() {
	let loaded = characters(
		"character_trait_definition a { CharacterTrait = base:fit, Texture = media/ui/Traits/trait_fit.png, } \
         character_profession_definition b { CharacterProfession = base:chef, IconPathName = profession_chef, } \
         character_trait_definition c { CharacterTrait = base:unfit, IconPathName = profession_chef, }",
	);
	assert_eq!(
		the_trait(&loaded, "base:fit")
			.unwrap()
			.texture_path
			.as_deref(),
		Some("media/ui/Traits/trait_fit.png")
	);
	assert_eq!(
		loaded.professions[0].texture_path.as_deref(),
		Some("profession_chef")
	);
	assert_eq!(
		the_trait(&loaded, "base:unfit").unwrap().texture_path,
		None,
		"a trait reads `Texture`, not `IconPathName`"
	);
}
