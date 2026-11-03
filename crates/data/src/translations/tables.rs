//! The 30 translation tables, their read order and the key starts that route `getText` to them.
//! spec: data.translations.001 F3, K1.

/// One table file of a language folder.
pub struct TableDef {
    /// The file name without `.json`.
    pub name: &'static str,
    /// `getText` keys starting with one of these are looked up here; none for tables only named lookups reach.
    pub key_starts: &'static [&'static str],
}

/// The tables in the order the game reads them (R6).
pub const TABLES: [TableDef; 30] = [
    TableDef {
        name: "Tooltip",
        key_starts: &["Tooltip_"],
    },
    TableDef {
        name: "IG_UI",
        key_starts: &["IGUI_"],
    },
    TableDef {
        name: "Recipes",
        key_starts: &[],
    },
    TableDef {
        name: "RecipeGroups",
        key_starts: &[],
    },
    TableDef {
        name: "Farming",
        key_starts: &["Farming_"],
    },
    TableDef {
        name: "ContextMenu",
        key_starts: &["ContextMenu_"],
    },
    TableDef {
        name: "SurvivalGuide",
        key_starts: &["SurvivalGuide_"],
    },
    TableDef {
        name: "UI",
        key_starts: &["UI_"],
    },
    TableDef {
        name: "Items",
        key_starts: &[],
    },
    TableDef {
        name: "ItemName",
        key_starts: &[],
    },
    TableDef {
        name: "Moodles",
        key_starts: &["Moodles_"],
    },
    TableDef {
        name: "Sandbox",
        key_starts: &["Sandbox_"],
    },
    TableDef {
        name: "Challenge",
        key_starts: &["Challenge_"],
    },
    TableDef {
        name: "Stash",
        key_starts: &["Stash_"],
    },
    TableDef {
        name: "Moveables",
        key_starts: &[],
    },
    TableDef {
        name: "MakeUp",
        key_starts: &["MakeUp"],
    },
    TableDef {
        name: "GameSound",
        key_starts: &["GameSound_"],
    },
    TableDef {
        name: "DynamicRadio",
        key_starts: &["AEBS_"],
    },
    TableDef {
        name: "EvolvedRecipeName",
        key_starts: &[],
    },
    TableDef {
        name: "Recorded_Media",
        key_starts: &["RM_"],
    },
    TableDef {
        name: "SurvivorNames",
        key_starts: &["SurvivorName_", "SurvivorSurname_"],
    },
    TableDef {
        name: "Attributes",
        key_starts: &["Attributes_"],
    },
    TableDef {
        name: "Fluids",
        key_starts: &["Fluid_"],
    },
    TableDef {
        name: "Print_Media",
        key_starts: &["Print_Media_"],
    },
    TableDef {
        name: "Print_Text",
        key_starts: &["Print_Text_"],
    },
    TableDef {
        name: "Entity",
        key_starts: &["EC_"],
    },
    TableDef {
        name: "RadioData",
        key_starts: &["RD_"],
    },
    TableDef {
        name: "BodyParts",
        key_starts: &["BODYPART_"],
    },
    TableDef {
        name: "MapLabel",
        key_starts: &["MapLabel_"],
    },
    TableDef {
        name: "Credits",
        key_starts: &["credits_"],
    },
];

/// The table that is not emptied when a reload starts (R5).
pub const KEPT_ON_RELOAD: &str = "Entity";
/// The table whose English text is also kept apart (K5).
pub const MEDIA_TABLE: &str = "Recorded_Media";

/// K1: the table a `getText` key is routed to.
pub fn table_for_key(key: &str) -> Option<&'static str> {
    TABLES
        .iter()
        .find(|table| table.key_starts.iter().any(|start| key.starts_with(start)))
        .map(|table| table.name)
}
