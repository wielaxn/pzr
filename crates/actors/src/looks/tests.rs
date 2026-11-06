//! Tests of wearing an outfit over invented game and mod folders in memory: the merge and prefix rules end to end,
//! the order of the slots, chances and default clothing, and dressing from files that are broken.

use pz_core::rng::WorldRng;
use pz_data_appearance::AppearanceData;
use pz_data_appearance::files::{AppearanceSource, MemoryFolder};
use pz_data_appearance::guid_table::GUID_TABLE_PATH;
use pz_data_appearance::testing::{
	ITEM_DIR, NO_DEFAULTS, game_folder, item_file, outfit, outfit_file, reference, sources, table,
	valid_files,
};

use super::dressing::defaults::{DefaultClothing, GarmentForms};
use super::dressing::locations::BodyLocations;
use super::dressing::scripts::ClothingScripts;
use super::dressing::{DressSettings, Dresser};

fn locations() -> BodyLocations {
	let mut locations = BodyLocations::default();
	for id in ["base:hat", "base:shirt", "base:pads", "base:padsextra"] {
		locations.add_location(id, false);
	}
	locations
}

fn scripts() -> ClothingScripts {
	let mut scripts = ClothingScripts::default();
	scripts.add("Hat", "Base.Hat", Some("base:hat"));
	scripts.add("Shirt", "Base.Shirt", Some("base:shirt"));
	scripts.add("Pads", "Base.Pads", Some("base:pads"));
	scripts.add("PadsExtra", "Base.PadsExtra", Some("base:padsextra"));
	scripts.add("ModHat", "Mod.ModHat", Some("base:hat"));
	scripts
}

fn wear(data: &AppearanceData, outfit_name: &str, female: bool, times: usize) -> Vec<Vec<String>> {
	let locations = locations();
	let scripts = scripts();
	let defaults = DefaultClothing::default();
	let dresser = Dresser {
		data,
		scripts: &scripts,
		locations: &locations,
		defaults: &defaults,
		settings: DressSettings::default(),
	};
	let mut rng = WorldRng::from_seed(77);
	(0..times)
		.map(|_| {
			dresser
				.dress(outfit_name, female, &mut rng)
				.types()
				.iter()
				.map(|t| (*t).to_owned())
				.collect()
		})
		.collect()
}

#[test]
fn a_mod_outfit_replaces_the_game_outfit_of_the_same_name_in_place() {
	let data = AppearanceData::load(&sources());
	assert_eq!(
		data.outfits.sorted_names(false),
		["Plain", "Spawner", "police"]
	);
	assert_eq!(wear(&data, "Police", false, 1)[0], ["Mod.ModHat"]);
	assert!(wear(&data, "Police", true, 3).iter().all(Vec::is_empty));
	assert!(
		wear(&data, "NoSuchOutfit", false, 3)
			.iter()
			.all(Vec::is_empty)
	);
	assert!(wear(&data, "", false, 3).iter().all(Vec::is_empty));
	assert!(wear(&data, "  ", false, 3).iter().all(Vec::is_empty));
}

#[test]
fn spawn_with_guids_always_get_the_game_prefix_even_for_a_mods_outfit() {
	// Kept as the original does it (docs/parity/fixes.md, kept quirks): the mod's own `mx` is not found, the game's
	// `gx` is.
	let data = AppearanceData::load(&sources());
	assert_eq!(
		wear(&data, "Spawner", false, 1)[0],
		["Base.Pads", "Base.PadsExtra"]
	);
}

#[test]
fn items_are_worn_in_the_order_of_their_slots() {
	let data = AppearanceData::load(&sources());
	assert_eq!(
		wear(&data, "Plain", false, 1)[0],
		["Base.Hat", "Base.Shirt"]
	);
}

#[test]
fn a_reference_with_a_chance_is_worn_that_often() {
	let mut game = game_folder();
	game = game.with(
		"media/clothing/clothing.xml",
		&outfit_file(&outfit("Chancy", NO_DEFAULTS, &reference("gh", "0.3"))),
	);
	let data = AppearanceData::load(&[AppearanceSource::base_game(game)]);
	let worn = wear(&data, "Chancy", false, 4000)
		.iter()
		.filter(|w| !w.is_empty())
		.count();
	assert!((1050..1350).contains(&worn), "{worn}");
}

#[test]
fn default_clothing_is_added_when_an_outfit_asks_for_it() {
	let game = game_folder()
		.with(
			GUID_TABLE_PATH,
			&table(&[("Trousers", "gt"), ("Vest", "gv")]),
		)
		.with(
			&format!("{ITEM_DIR}Trousers.xml"),
			&item_file("<m_AllowRandomHue>true</m_AllowRandomHue>"),
		)
		.with(&format!("{ITEM_DIR}Vest.xml"), &item_file(""))
		.with(
			"media/clothing/clothing.xml",
			&outfit_file(&outfit("Bare", "", "")),
		);
	let data = AppearanceData::load(&[AppearanceSource::base_game(game)]);
	let mut locations = locations();
	locations.add_location("base:pants", false);
	locations.add_location("base:vest", false);
	let mut scripts = ClothingScripts::default();
	scripts.add("Trousers", "Base.Trousers", Some("base:pants"));
	scripts.add("Vest", "Base.Vest", Some("base:vest"));
	let one = |name: &str| vec![name.to_owned()];
	let defaults = DefaultClothing {
		pants: GarmentForms {
			hue: one("Trousers"),
			..GarmentForms::default()
		},
		tshirt: GarmentForms {
			tint: one("Vest"),
			..GarmentForms::default()
		},
		vest: GarmentForms {
			tint: one("Vest"),
			..GarmentForms::default()
		},
		tshirt_decal: GarmentForms::default(),
	};
	let dresser = Dresser {
		data: &data,
		scripts: &scripts,
		locations: &locations,
		defaults: &defaults,
		settings: DressSettings::default(),
	};
	let mut rng = WorldRng::from_seed(5);
	let worn = dresser.dress("bare", false, &mut rng);
	assert_eq!(worn.types(), ["Base.Trousers", "Base.Vest"]);
	assert!(
		worn.items[0].hue != 0.0
			|| (0..50).any(|_| dresser.dress("Bare", false, &mut rng).items[0].hue != 0.0)
	);
}

/// Every cut of a valid document, for each kind of file, then dressed from: nothing may panic and a broken file
/// gives no clothes.
#[test]
fn dressing_from_broken_files_never_panics() {
	for (path, text) in &valid_files() {
		let boundaries: Vec<usize> = (0..=text.len())
			.filter(|i| text.is_char_boundary(*i))
			.collect();
		for cut in boundaries {
			let broken = MemoryFolder::new().with(path, &text[..cut]);
			let data = AppearanceData::load(&[
				AppearanceSource::base_game(MemoryFolder::new()),
				AppearanceSource::mod_source("M", broken, MemoryFolder::new()),
			]);
			let _ = wear(&data, "A", false, 2);
		}
	}
}
