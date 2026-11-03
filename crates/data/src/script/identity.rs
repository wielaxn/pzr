//! What every named script object shares: module and name, the definitions it was built from, its source, and its
//! script version (spec item-derived-properties.md R3, R4; craft-recipes.md M3; fluids.md F12).

use crate::hashing::script_version;

use super::files::BASE_GAME_SOURCE_ID;
use super::reading::DefinitionOrigin;
use super::text::trim_script;

/// Text sources each definition contributes to the loaded body count (two per definition: source id and text).
const BODY_COUNT_PER_DEFINITION: u32 = 2;

/// The identity of a script object built from one or more definitions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Identity {
    pub module: String,
    pub name: String,
    /// Source id and body text of each definition, in load order.
    pub bodies: Vec<(String, String)>,
    /// File of the last definition.
    pub file_name: String,
}

impl Identity {
    /// A new identity with no definition yet.
    pub fn new(module: &str, name: &str) -> Identity {
        Identity {
            module: module.to_owned(),
            name: name.to_owned(),
            bodies: Vec::new(),
            file_name: String::new(),
        }
    }

    /// Records one definition (its block text from the kind word to the closing brace).
    pub fn add_definition(&mut self, origin: DefinitionOrigin<'_>, body: &str) {
        self.bodies
            .push((origin.source_id.to_owned(), body.to_owned()));
        self.file_name = origin.file_name.to_owned();
    }

    /// `<module>.<name>`.
    pub fn full_name(&self) -> String {
        format!("{}.{}", self.module, self.name)
    }

    /// Source id of the last definition.
    pub fn source_id(&self) -> &str {
        self.bodies.last().map_or("", |(source, _)| source)
    }

    /// The last definition came from the base game (`isVanilla`).
    pub fn is_vanilla(&self) -> bool {
        self.source_id() == BASE_GAME_SOURCE_ID
    }

    /// Some definition came from the base game (`getExistsAsVanilla`).
    pub fn exists_as_vanilla(&self) -> bool {
        self.bodies
            .iter()
            .any(|(source, _)| source == BASE_GAME_SOURCE_ID)
    }

    /// `getLoadedScriptBodyCount`: twice the number of definitions.
    pub fn loaded_body_count(&self) -> u32 {
        u32::try_from(self.bodies.len()).unwrap_or(u32::MAX) * BODY_COUNT_PER_DEFINITION
    }

    /// R3 over the full name and the definitions.
    pub fn script_version(&self) -> i64 {
        script_version(&self.full_name(), &self.bodies)
    }
}

/// The key and value of an entry split at its first `=`, both trimmed; `None` when either is empty (fluids.md F1,
/// craft-recipes.md P1).
pub fn split_at_first_equals(piece: &str) -> Option<(&str, &str)> {
    let (key, value) = piece.split_once('=')?;
    let (key, value) = (trim_script(key), trim_script(value));
    (!key.is_empty() && !value.is_empty()).then_some((key, value))
}

/// The name of a block whose kind word may also occur inside the name: every occurrence of the kind word, in the
/// exact case it is written, is removed from the header and the rest trimmed (spec evolved-recipes.md E1, fixing.md
/// F1, timed-actions.md T1, models.md M1, sounds.md S1).
pub fn name_without_kind_word(header: &str, kind_word: &str) -> String {
    trim_script(&header.replace(kind_word, "")).to_owned()
}
