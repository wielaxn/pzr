//! Tests of the appearance files read together: invented game and mod folders in memory, the merge and prefix
//! rules end to end, the wearing of an outfit, and files that are broken in every way a mod author can break them.

use pz_core::rng::WorldRng;

use super::AppearanceData;
use super::dressing::defaults::{DefaultClothing, GarmentForms};
use super::dressing::locations::BodyLocations;
use super::dressing::scripts::ClothingScripts;
use super::dressing::{DressSettings, Dresser};
use super::files::{AppearanceSource, MemoryFolder};
use super::guid_table::GUID_TABLE_PATH;

const ITEM_DIR: &str = "media/clothing/clothingItems/";

fn table(pairs: &[(&str, &str)]) -> String {
    let entries: String = pairs
        .iter()
        .map(|(name, guid)| {
            format!("<files><path>{ITEM_DIR}{name}.xml</path><guid>{guid}</guid></files>")
        })
        .collect();
    format!("<fileGuidTable>{entries}</fileGuidTable>")
}

fn item_file(extra: &str) -> String {
    format!("<clothingItem>{extra}</clothingItem>")
}

fn outfit(name: &str, flags: &str, items: &str) -> String {
    format!("<m_MaleOutfits><m_Name>{name}</m_Name>{flags}{items}</m_MaleOutfits>")
}

fn reference(guid: &str, probability: &str) -> String {
    format!(
        "<m_items><itemGUID>{guid}</itemGUID><probability>{probability}</probability></m_items>"
    )
}

fn outfit_file(outfits: &str) -> String {
    format!("<outfitManager>{outfits}</outfitManager>")
}

const NO_DEFAULTS: &str = "<m_Top>false</m_Top><m_Pants>false</m_Pants>";

fn game_folder() -> MemoryFolder {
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

fn mod_folder() -> MemoryFolder {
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

fn sources() -> Vec<AppearanceSource> {
    vec![
        AppearanceSource::base_game(game_folder()),
        AppearanceSource::mod_source("Mod", mod_folder(), MemoryFolder::new()),
    ]
}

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

/// Every cut of a valid document, and some garbage, for each kind of file: nothing may panic and a broken file
/// adds nothing.
#[test]
fn broken_files_never_panic_and_add_nothing() {
    let valid = [
        ("media/clothing/clothing.xml", outfit_file(&outfit("A", "", &reference("gh", "1")))),
        ("media/hairStyles/hairStyles.xml", "<hairStyles><male><name>A</name><alternate category='c' style='s'/></male></hairStyles>".to_owned()),
        ("media/hairStyles/beardStyles.xml", "<beardStyles><style><name>A</name></style></beardStyles>".to_owned()),
        ("media/voiceStyles/voiceStyles.xml", "<voiceStyles><style><name>A</name><prefix>P</prefix></style></voiceStyles>".to_owned()),
        ("media/clothing/clothingDecals.xml", "<clothingDecals><group><name>A</name><decal>d</decal></group></clothingDecals>".to_owned()),
        (GUID_TABLE_PATH, table(&[("Hat", "gh")])),
        ("media/clothing/clothingItems/Hat.xml", item_file("<m_Masks>1</m_Masks>")),
    ];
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
            let _ = wear(&data, "A", false, 2);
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
