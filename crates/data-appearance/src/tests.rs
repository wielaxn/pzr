//! Tests of the appearance files read together: invented game and mod folders in memory, the merge and prefix
//! rules end to end, and files that are broken in every way a mod author can break them.

use super::AppearanceData;
use super::files::{AppearanceSource, MemoryFolder};
use super::guid_table::GUID_TABLE_PATH;
use super::testing::{ITEM_DIR, game_folder, item_file, mod_folder, sources, table, valid_files};

#[test]
fn guids_carry_their_source_and_a_mod_file_at_a_game_path_changes_the_game_item() {
	let mut mod_files = mod_folder();
	mod_files = mod_files.with(
		&format!("{ITEM_DIR}Shirt.xml"),
		&item_file("<m_MaleModel>replaced</m_MaleModel>"),
	);
	let data = AppearanceData::load(&[
		AppearanceSource::base_game(game_folder()),
		AppearanceSource::mod_source("Mod", mod_files, MemoryFolder::new()),
	]);
	assert_eq!(
		data.asset_of_guid("GAME-gs").unwrap().male_model.as_deref(),
		Some("replaced")
	);
	assert_eq!(data.asset_of_guid("Mod-mh").unwrap().guid, "Mod-mh");
	assert!(data.asset_of_guid("mh").is_none());
	assert_eq!(
		data.asset_of_clothing_item("modhat").unwrap().name,
		"ModHat"
	);
}

#[test]
fn a_mod_table_entry_for_a_game_path_makes_the_mod_guid_the_items_guid() {
	let data = AppearanceData::load(&sources());
	assert_eq!(data.asset_of_clothing_item("Pads").unwrap().guid, "Mod-mp");
	assert_eq!(data.asset_of_guid("game-gp").unwrap().name, "Pads");
}

/// Every cut of a valid document, and some garbage, for each kind of file: nothing may panic and a broken file
/// adds nothing.
#[test]
fn broken_files_never_panic_and_add_nothing() {
	let valid = valid_files();
	for (path, text) in &valid {
		let boundaries: Vec<usize> = (0..=text.len())
			.filter(|i| text.is_char_boundary(*i))
			.collect();
		for cut in boundaries {
			let broken = MemoryFolder::new().with(path, &text[..cut]);
			let data = AppearanceData::load(&[
				AppearanceSource::base_game(MemoryFolder::new()),
				AppearanceSource::mod_source("M", broken, MemoryFolder::new()),
			]);
			let _ = data.outfits.sorted_names(false);
		}
	}
	for garbage in [
		"",
		"\0\0\0",
		"<",
		"<<<>>>",
		"\u{feff}",
		"not xml at all",
		"<a><b/>",
		"<hairStyles/><x/>",
	] {
		for (path, _) in &valid {
			let data = AppearanceData::load(&[AppearanceSource::base_game(
				MemoryFolder::new().with(path, garbage),
			)]);
			assert!(data.outfits.sorted_names(false).is_empty());
			assert!(data.hair.male.is_empty() && data.hair.female.is_empty());
			assert_eq!(data.beards.styles().len(), 1);
			assert_eq!(data.voices.styles().len(), 1);
		}
	}
}

#[test]
fn a_clothing_item_that_extends_itself_or_a_missing_file_still_reads() {
	let game = MemoryFolder::new()
		.with(GUID_TABLE_PATH, &table(&[("Loop", "g1"), ("Lost", "g2")]))
		.with(
			&format!("{ITEM_DIR}Loop.xml"),
			"<clothingItem x_extends='Loop.xml'><m_MaleModel>m</m_MaleModel></clothingItem>",
		)
		.with(
			&format!("{ITEM_DIR}Lost.xml"),
			"<clothingItem x_extends='nowhere.xml'><m_MaleModel>l</m_MaleModel></clothingItem>",
		);
	let data = AppearanceData::load(&[AppearanceSource::base_game(game)]);
	assert!(data.asset_of_clothing_item("Loop").unwrap().is_ready());
	assert_eq!(
		data.asset_of_clothing_item("Lost")
			.unwrap()
			.male_model
			.as_deref(),
		Some("l")
	);
}

#[test]
fn a_table_entry_whose_file_is_missing_or_broken_gives_an_asset_that_is_not_ready() {
	let game = MemoryFolder::new()
		.with(
			GUID_TABLE_PATH,
			&table(&[("Missing", "g1"), ("Broken", "g2"), ("Wrong", "g3")]),
		)
		.with(
			&format!("{ITEM_DIR}Broken.xml"),
			"<clothingItem><m_MaleModel>",
		)
		.with(&format!("{ITEM_DIR}Wrong.xml"), "<clothing/>");
	let data = AppearanceData::load(&[AppearanceSource::base_game(game)]);
	for name in ["Missing", "Broken", "Wrong"] {
		let asset = data.asset_of_clothing_item(name).unwrap();
		assert!(!asset.is_ready() && asset.male_model.is_none(), "{name}");
	}
}
