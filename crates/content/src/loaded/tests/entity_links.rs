//! Entities read together with the kinds they link to: the recipes a bench offers, the registry numbers after
//! the items, the names from the skins (spec entity-components.md K17, K19, R2).

use super::load;
use crate::LoadedScripts;
use pz_data_entity_scripts::entities::{
	NO_UI_DISPLAY_NAME, display_name_debug, entity_recipe_name,
};

fn entities(body: &str) -> LoadedScripts {
	load(&[("e.txt", &format!("module Base {{ {body} }}"))])
}

#[test]
fn a_bench_offers_the_recipes_whose_tags_match_its_query() {
	let loaded = load(&[(
		"r.txt",
		"module Base { craftRecipe Hammered { time = 1, tags = Forge, inputs { } } \
         craftRecipe Cooked { time = 1, tags = Oven;Forge, inputs { } } \
         craftRecipe Other { time = 1, tags = Other, inputs { } } \
         entity A { component CraftBench { Recipes = forge-oven, } } entity B { component CraftBench { Recipes = nothing, } } }",
	)]);
	let names = |entity: &str| -> Vec<String> {
		loaded
			.entities
			.get(entity)
			.unwrap()
			.bench_recipes(&loaded.recipes.craft_recipes)
			.iter()
			.map(|r| r.identity.name.clone())
			.collect()
	};
	assert_eq!(names("A"), ["Hammered"]);
	assert!(names("B").is_empty());
}

#[test]
fn entities_are_numbered_after_the_items_by_bucket_then_first_met() {
	let loaded = entities(
		"item Axe { } item Saw { } entity A { } entity B { } entity C { enabled = false, }",
	);
	let ids: Vec<u32> = ["A", "B"]
		.iter()
		.map(|n| loaded.entities.get(n).unwrap().registry_id)
		.collect();
	assert!(ids.iter().all(|id| (2..5).contains(id)), "{ids:?}");
	assert_ne!(ids[0], ids[1]);
	assert_eq!(loaded.items.registry_len, 2);
}

#[test]
fn an_entity_recipe_takes_its_name_from_its_skin_style() {
	use pz_data::tables::TranslationTable;
	use pz_data_entity_scripts::xui_skins::SkinTexts;
	let loaded = load(&[(
		"n.txt",
		"module Base { xuiConfig P { String { styleBar, } } \
         xuiSkin default { entity { DisplayName = Generic Entity, } entity ES_A { DisplayName = Fine Bench, } } \
         xuiSkin Other { entity ES_A { DisplayName = Other Bench, } } \
         entity WithUi { component UiConfig { entityStyle = ES_A, } } \
         entity OtherSkin { component UiConfig { xuiSkin = Other, entityStyle = ES_A, } } \
         entity UnknownStyle { component UiConfig { entityStyle = ES_Missing, } } \
         entity UnknownSkin { component UiConfig { xuiSkin = Nope, entityStyle = ES_A, } } \
         entity NoUi { } }",
	)]);
	let recipes = TranslationTable::from_json(
		r#"{"NoUi":"No Ui Translated","FineBench":"Fine Bench (translated)"}"#,
	);
	let entity_texts = TranslationTable::default();
	let texts = SkinTexts {
		recipe_names: &recipes,
		entity_texts: &entity_texts,
	};
	let name = |entity: &str| entity_recipe_name(&loaded.entities, &loaded.skins, &texts, entity);
	assert_eq!(name("WithUi"), "Fine Bench (translated)");
	assert_eq!(name("OtherSkin"), "Other Bench");
	assert_eq!(name("UnknownStyle"), "Generic Entity");
	assert_eq!(name("UnknownSkin"), "Fine Bench (translated)");
	assert_eq!(name("NoUi"), "No Ui Translated");
	assert_eq!(name("Nobody"), "Nobody");
	assert_eq!(
		display_name_debug(&loaded.entities, &loaded.skins, &texts, "NoUi"),
		NO_UI_DISPLAY_NAME
	);
}
