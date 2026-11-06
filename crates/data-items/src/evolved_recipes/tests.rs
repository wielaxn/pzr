//! Evolved recipe rules on invented scripts (spec evolved-recipes.md; cases mirror experiment E24).

use crate::evolved_recipes::{EvolvedRecipe, EvolvedRecipeCatalog, EvolvedRecipeReader};
use pz_data::tables::TranslationTable;
use pz_data::test_support::read_modules;

/// Reads the invented files with the evolved recipe reader alone.
fn load(files: &[(&str, &str)]) -> EvolvedRecipeCatalog {
	let mut reader = EvolvedRecipeReader::default();
	read_modules(files, |module, origin| reader.read_module(module, origin));
	reader.finish()
}

fn recipe<'l>(loaded: &'l EvolvedRecipeCatalog, name: &str) -> Option<&'l EvolvedRecipe> {
	loaded.recipes.iter().find(|r| r.identity.name == name)
}

fn names(loaded: &EvolvedRecipeCatalog) -> Vec<&str> {
	loaded
		.recipes
		.iter()
		.map(|r| r.identity.name.as_str())
		.collect()
}

#[test]
fn a_full_block_sets_every_value() {
	let loaded = load(&[(
		"a.txt",
		"module Base { evolvedrecipe Zz Full { BaseItem = Base.Pot, ResultItem = Mod.Soup, Name = Zz Soup, \
         MaxItems = 7, MinimumWater = 0.9, Cookable = false, AddIngredientIfCooked = TRUE, IsHidden = true, \
         AllowFrozenItem = yes, AddIngredientSound = Slurp, Template = ZzTpl, } }",
	)]);
	let r = recipe(&loaded, "Zz Full").unwrap();
	assert_eq!(r.base_item.as_deref(), Some("Base.Pot"));
	assert_eq!(r.result_item.as_deref(), Some("Mod.Soup"));
	assert_eq!(r.result_item_name(), Some("Soup"));
	assert_eq!((r.max_items, r.minimum_water), (7, 0.9));
	assert!(r.cookable && r.add_ingredient_if_cooked && r.hidden);
	assert!(!r.allow_frozen);
	assert_eq!(r.add_ingredient_sound.as_deref(), Some("Slurp"));
	assert_eq!(r.template_name(), "ZzTpl");
}

#[test]
fn a_block_that_sets_nothing_has_the_defaults() {
	let loaded = load(&[("a.txt", "module Base { evolvedrecipe ZzEmpty { } }")]);
	let r = recipe(&loaded, "ZzEmpty").unwrap();
	assert_eq!((r.base_item.as_ref(), r.result_item.as_ref()), (None, None));
	assert_eq!((r.max_items, r.minimum_water, r.cookable), (0, 0.0, false));
	assert_eq!(r.template_name(), "ZzEmpty");
	assert_eq!(r.result_item_name(), None);
}

#[test]
fn keys_are_case_sensitive_and_the_last_entry_needs_no_comma() {
	let loaded = load(&[(
		"a.txt",
		"module Base { evolvedrecipe Lower { baseitem = Base.Pot, maxitems = 4 } \
         evolvedrecipe NoComma { BaseItem = Base.Pan, ResultItem = Base.Fry } }",
	)]);
	let lower = recipe(&loaded, "Lower").unwrap();
	assert_eq!((lower.base_item.as_ref(), lower.max_items), (None, 0));
	let no_comma = recipe(&loaded, "NoComma").unwrap();
	assert_eq!(no_comma.result_item.as_deref(), Some("Base.Fry"));
}

#[test]
fn the_kind_word_is_removed_from_the_name_wherever_it_occurs() {
	let loaded = load(&[(
		"a.txt",
		"module Base { evolvedrecipe Zzevolvedrecipez { } }",
	)]);
	assert_eq!(names(&loaded), ["Zzz"]);
}

#[test]
fn a_bad_max_or_water_removes_the_recipe_and_loading_continues() {
	let loaded = load(&[(
		"a.txt",
		"module Base { evolvedrecipe BadMax { MaxItems = 1.5, } evolvedrecipe BadWater { MinimumWater = x, } \
         evolvedrecipe BlankMax { MaxItems = , } evolvedrecipe Fine { MaxItems = 2, } }",
	)]);
	assert_eq!(names(&loaded), ["Fine"]);
	assert_eq!(loaded.problems.len(), 3);
}

#[test]
fn disabled_and_debug_only_recipes_are_not_listed() {
	let loaded = load(&[(
		"a.txt",
		"module Base { evolvedrecipe Off { enabled = FALSE, } evolvedrecipe Dbg { DebugOnly = true, } \
         evolvedrecipe On { Enabled = true, } }",
	)]);
	assert_eq!(names(&loaded), ["On"]);
}

#[test]
fn definitions_merge_key_by_key_and_cookable_stays_on() {
	let loaded = load(&[
		(
			"a.txt",
			"module Base { evolvedrecipe M { BaseItem = Base.Pot, MaxItems = 2, Cookable = true, Name = First, } \
             evolvedrecipe M { MaxItems = 5, ResultItem = Base.Soup, Cookable = false, } }",
		),
		(
			"b.txt",
			"module Base { evolvedrecipe M { Name = Last, MaxItems = 1, MaxItems = 6, } }",
		),
	]);
	let r = recipe(&loaded, "M").unwrap();
	assert_eq!(r.base_item.as_deref(), Some("Base.Pot"));
	assert_eq!(r.result_item.as_deref(), Some("Base.Soup"));
	assert_eq!((r.max_items, r.cookable), (6, true));
	assert_eq!(r.original_name(), "Last");
	assert_eq!(r.identity.loaded_body_count(), 6);
}

#[test]
fn a_later_bad_definition_removes_the_recipe_whole() {
	let loaded = load(&[(
		"a.txt",
		"module Base { evolvedrecipe M { MaxItems = 2, } evolvedrecipe M { MaxItems = no, } }",
	)]);
	assert!(recipe(&loaded, "M").is_none());
}

#[test]
fn the_display_name_is_looked_up_whole_in_the_english_names() {
	let loaded = load(&[(
		"a.txt",
		"module Base { evolvedrecipe AddTimer { } evolvedrecipe Other { Name = Add Timer, } }",
	)]);
	let table = TranslationTable::from_json(r#"{"AddTimer": "Add Timer to Bomb"}"#);
	assert_eq!(
		recipe(&loaded, "AddTimer").unwrap().display_name(&table),
		"Add Timer to Bomb"
	);
	assert_eq!(
		recipe(&loaded, "Other").unwrap().display_name(&table),
		"Add Timer"
	);
	assert_eq!(recipe(&loaded, "Other").unwrap().block_name(), "Other");
}

#[test]
fn garbage_scripts_do_not_panic() {
	for text in [
		"module Base { evolvedrecipe",
		"module Base { evolvedrecipe X { = , = = , }",
		"module Base { evolvedrecipe { BaseItem = } }",
		"evolvedrecipe X { }",
		"module Base { evolvedrecipe X { a { b { } } c = d } }",
	] {
		let _ = load(&[("a.txt", text)]);
	}
}
