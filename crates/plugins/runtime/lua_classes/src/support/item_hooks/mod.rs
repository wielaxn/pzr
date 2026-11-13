//! The creation functions of the engine's own `ItemCodeOnCreate` class: what they draw for a new item and what they write into its name, mod data
//! and fields (spec: sim/item-oncreate.md OC1 to OC19, the tables in `spec/data/item-oncreate-tables.tsv`). One file per family of functions.
//!
//! A function reads only the new item (its script's tags and lists, its display name, its fluid), the sandbox option `StartYear` (the date
//! functions), the translations of the language in force and the tables. It reads no clock and no world date. Every draw is made over table
//! rows and the text comes after. The draws come from the host's own generator, never in the stock's order (parity is by distribution).
//!
//! The functions run on the Lua side's one thread and are called by the item path of the Lua calls (`instanceItem`, `AddItem(text)`). An item the
//! engine makes on a thread of its own gets none, as in the original (OC1). An item the engine makes without a Lua call, on the main thread
//! (loot, a recipe's result), gets none either; the original gives those the function too (deviation D269, tagged below).

// pzr:dev D268 the draws run over the build's own tables only; rows that mods add to the original's registries are not drawn (no call of ours adds one)
// pzr:dev D269 an item the engine makes on the main thread without a Lua call (loot spawning, a recipe's result) gets no creation function; the original calls it
mod colours;
mod comic_books;
mod draw;
mod gas_mask;
mod magazine_date;
mod mannequins;
mod newspapers;
mod paper_items;
mod people;
mod photos;
mod print_media;
mod recipe_magazine;
mod schematics;
mod subject_book;
mod subject_magazine;
mod tv_magazines;

use pz_lua::Exception;

use crate::support::builder::Ctx;

/// A creation function: it takes the new item the call names.
pub type CreationFunction = fn(&Ctx<'_, '_>) -> Result<(), Exception>;

/// Every function of the class `ItemCodeOnCreate` by the name a script gives it in its `OnCreate` entry (the 58 names of the build).
pub const CREATION_FUNCTIONS: &[(&str, CreationFunction)] = &[
	("onCreateSubjectBook", subject_book::on_create_subject_book),
	("onCreateRecipeMagazine", recipe_magazine::on_create_recipe_magazine),
	("onCreateSubjectMagazine", subject_magazine::on_create_subject_magazine),
	("onCreateTVMagazine", tv_magazines::on_create_tv_magazine),
	("onCreateHottieZ", tv_magazines::on_create_hottie_z),
	("onCreateOldNewspaper", newspapers::on_create_old_newspaper),
	("onCreateRecentNewspaper", newspapers::on_create_recent_newspaper),
	("onCreateDispatchNewNewspaper", newspapers::on_create_dispatch_newspaper),
	("onCreateHeraldNewNewspaper", newspapers::on_create_herald_newspaper),
	("onCreateKnewsNewNewspaper", newspapers::on_create_knews_newspaper),
	("onCreateTimesNewNewspaper", newspapers::on_create_times_newspaper),
	("onCreateComicBook", comic_books::on_create_comic_book),
	("onCreateComicBookRetail", comic_books::on_create_comic_book_retail),
	("onCreatePhoto", photos::on_create_photo),
	("onCreateSecretPhoto", photos::on_create_secret_photo),
	("onCreateRacyPhoto", photos::on_create_racy_photo),
	("onCreateVeryOldPhoto", photos::on_create_very_old_photo),
	("onCreateDoodle", photos::on_create_doodle),
	("onCreateDoodleKids", photos::on_create_doodle_kids),
	("onCreatePostcard", photos::on_create_postcard),
	("onCreateSnowGlobe", photos::on_create_snow_globe),
	("onCreateLocket", photos::on_create_locket),
	("onCreateDogTagPet", photos::on_create_dog_tag_pet),
	("onCreateCatalogue", print_media::on_create_catalogue),
	("onCreateRpgManual", print_media::on_create_rpg_manual),
	("onCreateBrochure", print_media::on_create_brochure),
	("onCreateFlier", print_media::on_create_flier),
	("onCreateFlierNolan", print_media::on_create_flier_nolan),
	("onCreateExplosivesSchematic", schematics::on_create_explosives_schematic),
	("onCreateMeleeWeaponSchematic", schematics::on_create_melee_weapon_schematic),
	("onCreateBlacksmithToolsSchematic", schematics::on_create_blacksmith_tools_schematic),
	("onCreateArmorSchematic", schematics::on_create_armor_schematic),
	("onCreateCookwareSchematic", schematics::on_create_cookware_schematic),
	("onCreateSurvivalSchematic", schematics::on_create_survival_schematic),
	("onCreateSewingPattern", schematics::on_create_sewing_pattern),
	("onCreateRecipeClipping", schematics::on_create_recipe_clipping),
	("onCreateGenericMail", paper_items::on_create_generic_mail),
	("onCreateLetterHandwritten", paper_items::on_create_letter_handwritten),
	("onCreatePaperwork", paper_items::on_create_paperwork),
	("onCreateStockCertificate", paper_items::on_create_stock_certificate),
	("scratchTicketWinner", paper_items::on_create_scratch_ticket_winner),
	("onCreateIDCard", people::on_create_id_card),
	("onCreateIDCardMale", people::on_create_id_card_male),
	("onCreateIDCardFemale", people::on_create_id_card_female),
	("onCreateMonogram", people::on_create_monogram),
	("onCreateBusinessCard", people::on_create_business_card),
	("onCreateBusinessCardNolan", people::on_create_business_card_nolan),
	("onCreateLipstick", colours::on_create_lipstick),
	("onCreateFabricRoll", colours::on_create_fabric_roll),
	("onCreateSprayPaint", colours::on_create_spray_paint),
	("onCreateToyPlane", colours::on_create_toy_plane),
	("onCreateRandomColor", colours::on_create_random_colour),
	("onCreateSodaCan", colours::on_create_soda_can),
	("onCreateHairDyeBottle", colours::on_create_hair_dye_bottle),
	("onCreatePopBottle", colours::on_create_pop_bottle),
	("onCreateGasMask", gas_mask::on_create_gas_mask),
	("onCreateScarecrow", mannequins::on_create_scarecrow),
	("onCreateSkeletonDisplay", mannequins::on_create_skeleton_display),
];

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_class_has_the_58_functions_the_build_names() {
		assert_eq!(CREATION_FUNCTIONS.len(), 58);
	}

	#[test]
	fn no_name_is_listed_twice() {
		let mut names: Vec<&str> = CREATION_FUNCTIONS.iter().map(|(name, _)| *name).collect();
		names.sort_unstable();
		names.dedup();
		assert_eq!(names.len(), CREATION_FUNCTIONS.len());
	}
}
