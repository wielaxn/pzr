//! Craft recipe rules on invented scripts (spec craft-recipes.md; cases mirror experiment E16).

use super::load;
use crate::LoadedScripts;
use pz_core::WorldRng;
use pz_data::test_support::random_script;
use pz_data_items::recipes::view::{can_be_researched, research_skill_level};
use pz_data_items::recipes::{CraftRecipe, ENTITY_RECIPE_TAG, perks};

const ITEMS: &str = "module Base { item A { Tags = Thermal, } item B { } item C { } item G { } item H { } \
    item I { } item P { } item R { } item L { ResearchableRecipes = NoSuchRecipe, } }";

fn with_recipes(recipes: &str) -> LoadedScripts {
	load(&[("a_items.txt", ITEMS), ("b_recipes.txt", recipes)])
}

fn recipe<'l>(l: &'l LoadedScripts, name: &str) -> Option<&'l CraftRecipe> {
	l.recipes
		.craft_recipes
		.iter()
		.chain(&l.recipes.entity_recipes)
		.find(|r| r.identity.name == name)
}

fn used_in(l: &LoadedScripts, full: &str) -> Vec<String> {
	l.items
		.catalog
		.get(full)
		.unwrap()
		.recipe_values()
		.used_in
		.clone()
}

#[test]
fn keys_split_at_the_first_equals_and_blank_entries_are_ignored() {
	let l = with_recipes(
		"module Base { craftRecipe Z { Tooltip = a=b, time = , strayword, ZzFoo = 1, } }",
	);
	let z = recipe(&l, "Z").unwrap();
	assert_eq!((z.tooltip.as_deref(), z.time), (Some("a=b"), 50));
}

#[test]
fn reading_errors_remove_the_recipe() {
	let l = with_recipes(
		"module Base { craftRecipe T { time = abc, } craftRecipe F { inputs { item 1 [B] flags[prop1], } } \
         craftRecipe W { inputs { thing 1 [B], } } craftRecipe M { outputs { item 1 mapper:late, } itemMapper late { default = Base.C, } } \
         craftRecipe Plus { inputs { +item 1 [Base.C], } } craftRecipe Ok { inputs { item 1 [B], } } }",
	);
	for gone in ["T", "F", "W", "M", "Plus"] {
		assert!(recipe(&l, gone).is_none(), "{gone}");
	}
	assert_eq!(used_in(&l, "Base.B"), ["Ok"]);
}

#[test]
fn skills_skip_unknown_perks_and_low_required_levels() {
	let l = with_recipes(
		"module Base { craftRecipe S { SkillRequired = Woodwork:3;ZzNo:2;Cooking:0;Tailoring:x, \
         AutoLearnAny = Cooking:0, ResearchSkillLevel = 12, needToBeLearn = TRUE, } }",
	);
	let s = recipe(&l, "S").unwrap();
	let ids: Vec<(&str, i32)> = s
		.skill_required
		.iter()
		.flatten()
		.map(|k| (perks()[k.perk].id.as_str(), k.level))
		.collect();
	assert_eq!(ids, [("Woodwork", 3), ("Tailoring", 1)]);
	assert_eq!(s.auto_learn_any.as_ref().map(Vec::len), Some(1));
	assert_eq!(research_skill_level(s), 10);
	assert!(can_be_researched(s));
}

#[test]
fn amounts_clamp_and_differing_per_item_amounts_read_one() {
	let l = with_recipes(
		"module Base { craftRecipe Am { inputs { item -3 [R], item variable[1:3] [R], item 1 [2:R;C], item 5 [R;C], } \
         outputs { item 1 Base.C chance:2, item 1 Base.C chance:-1, } } }",
	);
	let am = recipe(&l, "Am").unwrap();
	let amounts: Vec<(f32, f32)> = am
		.inputs
		.iter()
		.map(|i| (i.amount.amount, i.amount.max))
		.collect();
	assert_eq!(amounts, [(0.0, 0.0), (1.0, 3.0), (1.0, 1.0), (5.0, 5.0)]);
	let chances: Vec<f32> = am.outputs.iter().map(|o| o.chance).collect();
	assert_eq!(chances, [1.0, 0.0]);
}

#[test]
fn used_in_lists_count_every_listed_name_and_tag() {
	let l = with_recipes(
		"module Base { craftRecipe Basic { inputs { item 1 [Base.A;C], item 2 tags[base:thermal] mode:keep, } } \
         craftRecipe Twice { inputs { item 1 [P;P;Base.P], } } craftRecipe Any { inputs { item 1 [*], } } \
         craftRecipe Mod { inputs { item 1 [ZzNope.B], } } }",
	);
	assert_eq!(used_in(&l, "Base.A"), ["Basic", "Basic"]);
	assert_eq!(used_in(&l, "Base.P"), ["Twice", "Twice", "Twice"]);
	assert_eq!(used_in(&l, "Base.B"), ["Mod"]);
}

#[test]
fn products_skip_packing_and_ammunition_and_mappers_make_their_results() {
	let l = with_recipes(
		"module Base { craftRecipe Pack { category = PACKING, outputs { item 1 Base.B, } } \
         craftRecipe Map { inputs { item 1 [Base.I] mappers[zm], } outputs { item 1 mapper:zm, } \
         itemMapper zm { Base.H = Base.I, default = Base.G, } } }",
	);
	let product = |full: &str| l.items.catalog.get(full).unwrap().recipe_values().product;
	assert!(!product("Base.B") && product("Base.G") && product("Base.H") && !product("Base.I"));
}

#[test]
fn researchable_lists_keep_key_names_and_add_researchable_makers() {
	let l = with_recipes(
		"module Base { craftRecipe Learn { needToBeLearn = true, outputs { item 1 Base.L, } } \
         craftRecipe NoRes { needToBeLearn = true, Tags = CannotBeResearched, outputs { item 1 Base.L, } } }",
	);
	let item = l.items.catalog.get("Base.L").unwrap();
	assert_eq!(item.recipe_values().researchable, ["NoSuchRecipe", "Learn"]);
}

#[test]
fn linked_items_pass_their_values_on_first_read_in_read_order() {
	let mut l = load(&[(
		"a.txt",
		"module T { item LA { ClothingItemExtra = T.LB, } item LB { ItemAfterCleaning = T.LC, } \
         item LC { ResearchableRecipes = Free, } craftRecipe Make { outputs { item 1 T.LC, } } }",
	)]);
	l.read_recipe_values_in_order(&["T.LA".to_owned(), "T.LB".to_owned(), "T.LC".to_owned()]);
	let values = |full: &str| l.items.catalog.get(full).unwrap().recipe_values().clone();
	assert!(values("T.LA").researchable.is_empty() && !values("T.LA").product);
	assert_eq!(values("T.LB").researchable, ["Free"]);
	assert!(values("T.LB").product);
}

#[test]
fn entity_recipes_get_their_tag_and_mark_build_use() {
	let l = with_recipes(
		"module Base { entity Ent { component CraftRecipe { Tags = Carpentry, inputs { item 1 [Base.B;Base.C], } } } \
         entity Plain { component SpriteConfig { } } }",
	);
	let ent = recipe(&l, "Ent").unwrap();
	assert_eq!(ent.tags, ["Carpentry", ENTITY_RECIPE_TAG]);
	assert_eq!(l.recipes.entity_recipes.len(), 1);
	assert!(
		l.items
			.catalog
			.get("Base.B")
			.unwrap()
			.recipe_values()
			.used_in_build
	);
}

#[test]
fn recipes_of_another_module_come_after_the_first_met_module() {
	let l = load(&[(
		"a.txt",
		"module Base { craftRecipe Basic { } } module ZzMod { craftRecipe Basic { } }",
	)]);
	let modules: Vec<&str> = l
		.recipes
		.craft_recipes
		.iter()
		.map(|r| r.identity.module.as_str())
		.collect();
	assert_eq!(modules, ["Base", "ZzMod"]);
}

/// Words of the recipe and fluid grammars, so random scripts reach those readers too.
const RECIPE_WORDS: [&str; 16] = [
	"module Base {",
	"craftRecipe R {",
	"fluid F {",
	"energy E {",
	"entity N { component CraftRecipe {",
	"inputs {",
	"outputs {",
	"item 1 [A;B]",
	"fluid 1.0 [Water]",
	"-fluid",
	"+item",
	"mapper:m",
	"itemMapper m {",
	"tags[x;y]",
	"Categories { Water,",
	"}",
];

#[test]
fn random_recipe_and_fluid_scripts_never_panic() {
	for seed in 0..1500 {
		let mut rng = WorldRng::from_seed(seed);
		let mut text = String::new();
		for _ in 0..rng.below(40) {
			if rng.chance(0.7) {
				text.push_str(RECIPE_WORDS[rng.below(RECIPE_WORDS.len() as u64) as usize]);
			} else {
				text.push_str(&random_script(&mut rng, 6));
			}
			text.push_str([" ", ", ", "\n"][rng.below(3) as usize]);
		}
		let result = std::panic::catch_unwind(|| {
			let mut loaded = load(&[("r.txt", &text)]);
			let order: Vec<String> = loaded
				.items
				.catalog
				.all()
				.iter()
				.map(|i| i.full_type())
				.collect();
			loaded.read_recipe_values_in_order(&order);
			let context = loaded.line_context();
			for recipe in loaded
				.recipes
				.craft_recipes
				.iter()
				.chain(&loaded.recipes.entity_recipes)
			{
				for line in &recipe.inputs {
					let _ = (
						context.possible_input_items(line),
						context.possible_input_fluids(line),
					);
				}
			}
		});
		assert!(result.is_ok(), "panic for seed {seed}: {text:?}");
	}
}
