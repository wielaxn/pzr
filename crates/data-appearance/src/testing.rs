//! Invented appearance files for tests: a game folder and a mod folder in memory, and the small builders for guid
//! tables, clothing items and outfits. Used by the tests of this crate and, through the `testing` feature, by the
//! tests of `pz-actors`, whose dressing rules read an [`AppearanceData`](super::AppearanceData).

use super::files::{AppearanceSource, MemoryFolder};
use super::guid_table::GUID_TABLE_PATH;

/// Where the clothing item files are.
pub const ITEM_DIR: &str = "media/clothing/clothingItems/";

/// A file guid table with one entry for each (item name, guid).
pub fn table(pairs: &[(&str, &str)]) -> String {
	let entries: String = pairs
		.iter()
		.map(|(name, guid)| {
			format!("<files><path>{ITEM_DIR}{name}.xml</path><guid>{guid}</guid></files>")
		})
		.collect();
	format!("<fileGuidTable>{entries}</fileGuidTable>")
}

/// A clothing item file with the given fields.
pub fn item_file(extra: &str) -> String {
	format!("<clothingItem>{extra}</clothingItem>")
}

/// A male outfit with the given name, flags and item references.
pub fn outfit(name: &str, flags: &str, items: &str) -> String {
	format!("<m_MaleOutfits><m_Name>{name}</m_Name>{flags}{items}</m_MaleOutfits>")
}

/// An outfit's reference to a clothing item by guid, with the chance of wearing it.
pub fn reference(guid: &str, probability: &str) -> String {
	format!(
		"<m_items><itemGUID>{guid}</itemGUID><probability>{probability}</probability></m_items>"
	)
}

/// An outfit file holding the given outfits.
pub fn outfit_file(outfits: &str) -> String {
	format!("<outfitManager>{outfits}</outfitManager>")
}

/// Outfit flags that switch every default garment off.
pub const NO_DEFAULTS: &str = "<m_Top>false</m_Top><m_Pants>false</m_Pants>";

/// An invented game folder: four items and two outfits.
pub fn game_folder() -> MemoryFolder {
	MemoryFolder::new()
		.with(
			GUID_TABLE_PATH,
			&table(&[
				("Hat", "gh"),
				("Shirt", "gs"),
				("Pads", "gp"),
				("PadsExtra", "gx"),
			]),
		)
		.with(
			&format!("{ITEM_DIR}Hat.xml"),
			&item_file("<m_BaseTextures>hat</m_BaseTextures>"),
		)
		.with(
			&format!("{ITEM_DIR}Shirt.xml"),
			&item_file("<m_MaleModel>s</m_MaleModel>"),
		)
		.with(
			&format!("{ITEM_DIR}Pads.xml"),
			&item_file("<m_SpawnWith>gx</m_SpawnWith>"),
		)
		.with(&format!("{ITEM_DIR}PadsExtra.xml"), &item_file(""))
		.with(
			"media/clothing/clothing.xml",
			&outfit_file(&format!(
				"{}{}",
				outfit(
					"Plain",
					NO_DEFAULTS,
					&(reference("gh", "1") + &reference("gs", "1"))
				),
				outfit("Police", NO_DEFAULTS, &reference("gh", "1")),
			)),
		)
}

/// An invented mod folder: one new item, one item that shadows a game path, two outfits.
pub fn mod_folder() -> MemoryFolder {
	MemoryFolder::new()
		.with(GUID_TABLE_PATH, &table(&[("ModHat", "mh"), ("Pads", "mp")]))
		.with(
			&format!("{ITEM_DIR}ModHat.xml"),
			&item_file("<m_BaseTextures>mod</m_BaseTextures>"),
		)
		.with(
			&format!("{ITEM_DIR}Pads.xml"),
			&item_file("<m_SpawnWith>mx</m_SpawnWith><m_SpawnWith>gx</m_SpawnWith>"),
		)
		.with(
			"media/clothing/clothing.xml",
			&outfit_file(&format!(
				"{}{}",
				outfit("police", NO_DEFAULTS, &reference("mh", "1")),
				outfit("Spawner", NO_DEFAULTS, &reference("mp", "1")),
			)),
		)
}

/// The game folder and one mod folder as sources.
pub fn sources() -> Vec<AppearanceSource> {
	vec![
		AppearanceSource::base_game(game_folder()),
		AppearanceSource::mod_source("Mod", mod_folder(), MemoryFolder::new()),
	]
}

/// One valid file of every kind, as path and text, for tests that break them.
pub fn valid_files() -> Vec<(&'static str, String)> {
	vec![
        ("media/clothing/clothing.xml", outfit_file(&outfit("A", "", &reference("gh", "1")))),
        ("media/hairStyles/hairStyles.xml", "<hairStyles><male><name>A</name><alternate category='c' style='s'/></male></hairStyles>".to_owned()),
        ("media/hairStyles/beardStyles.xml", "<beardStyles><style><name>A</name></style></beardStyles>".to_owned()),
        ("media/voiceStyles/voiceStyles.xml", "<voiceStyles><style><name>A</name><prefix>P</prefix></style></voiceStyles>".to_owned()),
        ("media/clothing/clothingDecals.xml", "<clothingDecals><group><name>A</name><decal>d</decal></group></clothingDecals>".to_owned()),
        (GUID_TABLE_PATH, table(&[("Hat", "gh")])),
        ("media/clothing/clothingItems/Hat.xml", item_file("<m_Masks>1</m_Masks>")),
    ]
}
