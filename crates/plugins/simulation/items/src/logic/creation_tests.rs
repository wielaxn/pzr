//! Making items from type texts on invented scripts (spec: sim/inventory-engine.md CR1 to CR8, SU4). The oracle's rows run through the probe host
//! (`tests/oracle/items/check_s1.py`); these cases pin the rules without an install.

use pz_data::tables::ItemNameTable;
use pz_data_tiles::SpriteTable;

use crate::logic::clothing_looks::ClothingLooks;
use crate::logic::environment::{EmptySuffix, ItemEnvironment};
use crate::logic::fluids::{FluidBook, FluidInfo};
use crate::logic::inventory::{ITEM_ID_MAX, ITEM_ID_MIN, ItemClass, ItemId, ItemStore};
use crate::logic::test_support::one;

const SCRIPTS: &str = "module Base {
	item Hammer { ItemType = base:weapon, DisplayCategory = ToolWeapon, Weight = 1.5, }
	item Nails { ItemType = base:normal, DisplayCategory = Material, Weight = 0.05, Count = 5, }
	item Shirt { ItemType = base:clothing, DisplayCategory = Clothing, Weight = 1.0, BodyLocation = base:shirt, }
	item Ghost { ItemType = base:clothing, DisplayCategory = Clothing, Hidden = true, }
	item Apple { ItemType = base:food, DisplayCategory = Food, Weight = 0.2, HungerChange = -16, }
	item Padlock { ItemType = base:key, DisplayCategory = Security, Padlock = true, }
	item Key1 { ItemType = base:key, DisplayCategory = Security, }
	item Moveable { ItemType = base:moveable, DisplayCategory = Furniture, }
	item Bottle {
		ItemType = base:normal, DisplayCategory = Water, Tooltip = Tooltip_Bottle,
		component FluidContainer { ContainerName = Plastic, Capacity = 1.0, PickRandomFluid = true, Fluids { fluid = Water:1.0, fluid = Seltzer:1.0, } }
	}
	item Can { ItemType = base:normal, DisplayCategory = Water, component FluidContainer { ContainerName = Plastic, Capacity = 2.0, Fluids { fluid = Water:1.0, } } }
	item Jar { ItemType = base:normal, DisplayCategory = Water, component FluidContainer { ContainerName = Glass, Capacity = 2.0, InitialPercent = 0.5, Fluids { fluid = Water:1.0, } } }
}";

fn fluid(name: &str) -> FluidInfo {
	FluidInfo {
		name: name.to_owned(),
		categories: Vec::new(),
		whitelist: None,
		blacklist: None,
		colour: [0.0, 0.0, 1.0],
		properties: [0.0; 14],
		poison_level: 0,
		has_properties: false,
	}
}

fn environment() -> ItemEnvironment {
	ItemEnvironment {
		catalog: one(SCRIPTS).catalog,
		fluids: FluidBook::from_infos(vec![fluid("Water"), fluid("Seltzer")]),
		clothing: ClothingLooks::default(),
		sprites: SpriteTable::default(),
		item_names: ItemNameTable::default(),
	}
}

fn make(
	env: &ItemEnvironment,
	store: &mut ItemStore,
	text: &str,
	empty_suffix: EmptySuffix,
) -> Option<ItemId> {
	env.make_item_from_text(store, text, empty_suffix)
}

fn made_type(
	env: &ItemEnvironment,
	text: &str,
	empty_suffix: EmptySuffix,
) -> Option<String> {
	let mut store = ItemStore::default();
	make(env, &mut store, text, empty_suffix).map(|item| store.item(item).full_type().to_owned())
}

#[test]
fn a_type_text_is_a_full_type_or_a_short_type_and_case_sensitive() {
	let env = environment();
	let made = |text: &str| made_type(&env, text, EmptySuffix::Allowed);
	assert_eq!(made("Base.Hammer").as_deref(), Some("Base.Hammer"));
	assert_eq!(made("Hammer").as_deref(), Some("Base.Hammer"));
	assert_eq!(made("base.hammer"), None);
	assert_eq!(made("Base.NoSuchThing"), None);
	assert_eq!(made(""), None);
}

#[test]
fn moveables_moveable_makes_the_moveable_item() {
	let env = environment();
	assert_eq!(
		made_type(&env, "Moveables.Moveable", EmptySuffix::Allowed).as_deref(),
		Some("Base.Moveable")
	);
	assert_eq!(made_type(&env, "Moveables.Nothing", EmptySuffix::Allowed), None);
}

#[test]
fn the_empty_suffix_makes_an_emptied_fluid_container_and_only_for_instance_item() {
	let env = environment();
	let mut store = ItemStore::default();
	let item = make(&env, &mut store, "Base.CanEmpty", EmptySuffix::Allowed).expect("made");
	assert_eq!(store.item(item).full_type(), "Base.Can");
	assert_eq!(store.item(item).fluid_container().expect("a fluid container").peek_amount(), 0.0);
	assert_eq!(make(&env, &mut store, "Base.CanEmpty", EmptySuffix::NotAllowed), None);
	assert_eq!(make(&env, &mut store, "Base.HammerEmpty", EmptySuffix::Allowed), None);
}

#[test]
fn ids_are_random_in_the_range_and_not_a_counter() {
	let env = environment();
	let mut store = ItemStore::default();
	let ids: Vec<i32> = (0..200)
		.map(|_| {
			let item = make(&env, &mut store, "Nails", EmptySuffix::Allowed).expect("made");
			store.item(item).game_id()
		})
		.collect();
	assert!(ids.iter().all(|id| (ITEM_ID_MIN..=ITEM_ID_MAX).contains(id)));
	let distinct: std::collections::HashSet<_> = ids.iter().collect();
	assert!(distinct.len() >= 199);
	assert!(ids.windows(2).any(|pair| pair[1] < pair[0]));
}

#[test]
fn the_same_world_seed_gives_the_same_ids() {
	let env = environment();
	let ids_of = |seed: u64| {
		let mut store = ItemStore::default();
		store.seed_creation_draws(seed);
		let item = make(&env, &mut store, "Nails", EmptySuffix::Allowed).expect("made");
		store.item(item).game_id()
	};
	assert_eq!(ids_of(7), ids_of(7));
	assert_ne!(ids_of(7), ids_of(8));
}

#[test]
fn the_class_follows_the_item_type_and_gives_the_category() {
	let env = environment();
	let mut store = ItemStore::default();
	let class_and_category = |store: &mut ItemStore, text: &str| {
		let item = make(&env, store, text, EmptySuffix::Allowed).expect("made");
		(store.item(item).class(), store.item(item).category_name())
	};
	assert_eq!(class_and_category(&mut store, "Hammer"), (ItemClass::Weapon, "Weapon"));
	assert_eq!(class_and_category(&mut store, "Apple"), (ItemClass::Food, "Food"));
	assert_eq!(class_and_category(&mut store, "Nails"), (ItemClass::Plain, "Item"));
	assert_eq!(class_and_category(&mut store, "Moveable"), (ItemClass::Moveable, "Item"));
	assert_eq!(class_and_category(&mut store, "Padlock"), (ItemClass::Key, "Key"));
}

#[test]
fn a_new_item_has_the_defaults_of_its_script() {
	let env = environment();
	let mut store = ItemStore::default();
	let nails = make(&env, &mut store, "Nails", EmptySuffix::Allowed).expect("made");
	let item = store.item(nails);
	assert_eq!((item.module(), item.type_name()), ("Base", "Nails"));
	assert_eq!(item.fields().count(), 5);
	assert_eq!((item.condition().current(), item.condition().max()), (10, 10));
	assert!(!item.fields().is_favorite() && item.fields().attached_slot() == -1);
	assert!(item.container().is_none());
	assert_eq!(item.facts().display_category(), "Material");
}

#[test]
fn a_hidden_item_with_no_weight_weighs_nothing() {
	let env = environment();
	let mut store = ItemStore::default();
	let ghost = make(&env, &mut store, "Ghost", EmptySuffix::Allowed).expect("made");
	let shirt = make(&env, &mut store, "Shirt", EmptySuffix::Allowed).expect("made");
	assert_eq!(store.item(ghost).actual_weight(), 0.0);
	assert_eq!(store.item(shirt).actual_weight(), 1.0);
}

#[test]
fn set_actual_weight_is_kept_by_plain_items_and_clothing_and_ignored_by_weapons_and_food() {
	let env = environment();
	let mut store = ItemStore::default();
	for (text, kept) in [("Nails", true), ("Shirt", true), ("Hammer", false), ("Apple", false)] {
		let item = make(&env, &mut store, text, EmptySuffix::Allowed).expect("made");
		let before = store.item(item).actual_weight();
		store.item_mut(item).set_actual_weight(7.0);
		let after = store.item(item).actual_weight();
		assert_eq!(after == 7.0, kept, "{text}: {before} then {after}");
	}
	let shirt = make(&env, &mut store, "Shirt", EmptySuffix::Allowed).expect("made");
	store.item_mut(shirt).set_actual_weight(7.0);
	assert_eq!(store.item(shirt).weight(), 7.0);
}

#[test]
fn a_padlock_gets_a_random_key_id_and_a_plain_key_none() {
	let env = environment();
	let mut store = ItemStore::default();
	let padlock_ids: std::collections::HashSet<i32> = (0..50)
		.map(|_| {
			let item = make(&env, &mut store, "Padlock", EmptySuffix::Allowed).expect("made");
			store.item(item).fields().key_id()
		})
		.collect();
	assert!(padlock_ids.len() >= 49);
	let key = make(&env, &mut store, "Key1", EmptySuffix::Allowed).expect("made");
	assert_eq!(store.item(key).fields().key_id(), -1);
}

#[test]
fn a_new_fluid_container_holds_its_script_fluid() {
	let env = environment();
	let mut store = ItemStore::default();
	let can = make(&env, &mut store, "Can", EmptySuffix::Allowed).expect("made");
	let fluids = store.item(can).fluid_container().expect("a fluid container");
	assert_eq!((fluids.peek_amount(), fluids.capacity()), (2.0, 2.0));
	let jar = make(&env, &mut store, "Jar", EmptySuffix::Allowed).expect("made");
	assert_eq!(store.item(jar).fluid_container().expect("a fluid container").peek_amount(), 1.0);
}

#[test]
fn a_random_fluid_picks_each_listed_fluid_in_turn() {
	let env = environment();
	let mut store = ItemStore::default();
	let book = &env.fluids;
	let picks: std::collections::HashSet<_> = (0..60)
		.map(|_| {
			let bottle = make(&env, &mut store, "Bottle", EmptySuffix::Allowed).expect("made");
			let fluids = store.item(bottle).fluid_container().expect("a fluid container");
			let entries = fluids.entries();
			assert_eq!(entries.len(), 1);
			book.info(entries[0].fluid).name.clone()
		})
		.collect();
	assert_eq!(picks.len(), 2);
}

const MODEL_SCRIPTS: &str = "module Base {
	item Photo {
		ItemType = base:literature, DisplayCategory = Literature,
		StaticModelsByIndex = Photo_Landscape1;Photo_People1;Photo_People2,
		WorldStaticModelsByIndex = Photo_Landscape1;Photo_People1;Photo_People2,
	}
	item Letter { ItemType = base:literature, DisplayCategory = Literature, WorldStaticModelsByIndex = Letter1;Letter2, }
	item Plain { ItemType = base:normal, DisplayCategory = Material, }
	item Jar {
		ItemType = base:normal, DisplayCategory = Water,
		component FluidContainer { ContainerName = Glass, Capacity = 2.0, InitialPercent = 0.5, Fluids { fluid = Water:1.0, } }
	}
}";

fn model_environment() -> ItemEnvironment {
	ItemEnvironment {
		catalog: one(MODEL_SCRIPTS).catalog,
		fluids: FluidBook::from_infos(vec![fluid("Water")]),
		clothing: ClothingLooks::default(),
		sprites: SpriteTable::default(),
		item_names: ItemNameTable::default(),
	}
}

#[test]
fn an_item_with_models_by_index_is_made_with_one_of_them() {
	let env = model_environment();
	let mut store = ItemStore::default();
	let mut seen = [false; 3];
	for _ in 0..60 {
		let photo = make(&env, &mut store, "Photo", EmptySuffix::Allowed).expect("a photo");
		let index = store.item(photo).creation().model_index();
		assert!((0..3).contains(&index), "index {index}");
		seen[index as usize] = true;
	}
	assert_eq!(seen, [true; 3]);
}

#[test]
fn the_longer_of_the_two_model_lists_gives_the_number_of_models() {
	let env = model_environment();
	let mut store = ItemStore::default();
	for _ in 0..30 {
		let letter = make(&env, &mut store, "Letter", EmptySuffix::Allowed).expect("a letter");
		assert!((0..2).contains(&store.item(letter).creation().model_index()));
	}
}

#[test]
fn an_item_without_models_by_index_has_no_model_index() {
	let env = model_environment();
	let mut store = ItemStore::default();
	let plain = make(&env, &mut store, "Plain", EmptySuffix::Allowed).expect("an item");
	assert_eq!(store.item(plain).creation().model_index(), -1);
}

#[test]
fn the_empty_suffix_takes_the_fluid_out_only_when_the_item_is_finished() {
	let env = model_environment();
	let mut store = ItemStore::default();
	let started =
		env.start_item_from_text(&mut store, "JarEmpty", EmptySuffix::Allowed).expect("a jar");
	let held = |store: &mut ItemStore| {
		store.item_mut(started.item).fluid_container_mut().expect("a container").peek_amount()
	};
	assert!(held(&mut store) > 0.0, "the creation function sees the script's fluid");
	env.finish_new_item(&mut store, started);
	assert_eq!(held(&mut store), 0.0);
}

#[test]
fn an_item_made_by_the_engine_itself_gets_no_creation_function() {
	let env = model_environment();
	let mut store = ItemStore::default();
	let photo = make(&env, &mut store, "Photo", EmptySuffix::Allowed).expect("a photo");
	assert!(!store.item(photo).fields().is_initialised());
	assert_eq!(store.item(photo).fields().name(), None);
}
