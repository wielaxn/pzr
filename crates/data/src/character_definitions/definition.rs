//! One trait or profession definition read from its block (spec character-definitions.md C1 to C6, C9).

use std::collections::BTreeMap;

use crate::items::{normalise_identifier, read_boolean, read_integer};
use crate::recipes::perk_index;
use crate::script::{Block, split_at_first_equals, split_list, trim_script};
use crate::tables::TranslationTable;

use super::registered::{REGISTERED_PROFESSIONS, REGISTERED_TRAITS};

/// C5: translation keys with this prefix are looked up in the interface text table.
const TRANSLATED_KEY_PREFIX: &str = "UI_";
/// C5: the text that becomes a line end in a translation (either case).
const LINE_BREAK_TAG: &str = "<br>";
/// C4: the level of a boost whose level is not an integer.
const UNREADABLE_LEVEL: i32 = 1;

/// The two kinds of definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefinitionKind {
    Trait,
    Profession,
}

impl DefinitionKind {
    /// The block kind word of the scripts.
    pub fn block_kind(self) -> &'static str {
        match self {
            DefinitionKind::Trait => "character_trait_definition",
            DefinitionKind::Profession => "character_profession_definition",
        }
    }

    /// The entry that names the type.
    fn type_key(self) -> &'static str {
        match self {
            DefinitionKind::Trait => "charactertrait",
            DefinitionKind::Profession => "characterprofession",
        }
    }

    /// V8: whether the game registers this type.
    fn is_registered(self, type_id: &str) -> bool {
        let registered: &[&str] = match self {
            DefinitionKind::Trait => &REGISTERED_TRAITS,
            DefinitionKind::Profession => &REGISTERED_PROFESSIONS,
        };
        registered.contains(&type_id)
    }
}

/// A trait or a profession of the character creation screen.
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterDefinition {
    pub kind: DefinitionKind,
    /// The registered identifier (`base:slowlearner`).
    pub type_id: String,
    pub ui_name_key: Option<String>,
    pub ui_description_key: Option<String>,
    pub cost: i32,
    /// Traits only: `IsProfessionTrait`, the trait costs nothing to take.
    pub is_free: bool,
    pub disabled_in_multiplayer: bool,
    /// Recipe names as written, not trimmed.
    pub granted_recipes: Vec<String>,
    pub granted_traits: Vec<String>,
    pub mutually_exclusive: Vec<String>,
    /// C4: level by perk id.
    pub xp_boosts: BTreeMap<String, i32>,
}

impl CharacterDefinition {
    /// C1 to C4, C9: reads one block. `Err` when the definition is not created: no registered type (C9) or a
    /// cost that is not an integer (C3).
    pub fn read(kind: DefinitionKind, block: &Block<'_>) -> Result<CharacterDefinition, String> {
        let mut definition = CharacterDefinition {
            kind,
            type_id: String::new(),
            ui_name_key: None,
            ui_description_key: None,
            cost: 0,
            is_free: false,
            disabled_in_multiplayer: false,
            granted_recipes: Vec::new(),
            granted_traits: Vec::new(),
            mutually_exclusive: Vec::new(),
            xp_boosts: BTreeMap::new(),
        };
        for (key, value) in block.entries().filter_map(split_at_first_equals) {
            definition.apply_entry(&key.to_ascii_lowercase(), value)?;
        }
        if !kind.is_registered(&definition.type_id) {
            return Err(format!(
                "`{}` is not a registered {}",
                definition.type_id,
                kind.block_kind()
            ));
        }
        Ok(definition)
    }

    /// C3: `key` is lowercase; unknown keys are ignored.
    fn apply_entry(&mut self, key: &str, value: &str) -> Result<(), String> {
        if key == self.kind.type_key() {
            self.type_id = normalise_identifier(value);
            return Ok(());
        }
        match key {
            "uiname" => self.ui_name_key = Some(value.to_owned()),
            "uidescription" => self.ui_description_key = Some(value.to_owned()),
            "cost" => {
                self.cost = read_integer(value)
                    .ok_or_else(|| format!("Cost = {value} is not an integer"))?;
            }
            "isprofessiontrait" => self.is_free = read_boolean(value),
            "disabledinmultiplayer" => self.disabled_in_multiplayer = read_boolean(value),
            "grantedrecipes" => self
                .granted_recipes
                .extend(split_list(value).into_iter().map(str::to_owned)),
            "grantedtraits" => self.granted_traits.extend(identifiers(value)),
            "mutuallyexclusivetraits" => self.mutually_exclusive.extend(identifiers(value)),
            "xpboosts" => self.add_boosts(value),
            _ => {}
        }
        Ok(())
    }

    /// C4: pieces `<perk id>=<level>`; a later piece for a perk replaces the earlier one.
    fn add_boosts(&mut self, value: &str) {
        for piece in split_list(value) {
            let Some((perk, level)) = piece.split_once('=') else {
                continue;
            };
            let perk = trim_script(perk);
            if perk_index(perk).is_some() {
                let level = read_integer(trim_script(level)).unwrap_or(UNREADABLE_LEVEL);
                self.xp_boosts.insert(perk.to_owned(), level);
            }
        }
    }

    /// C5: `getUIName`, `getLabel` and `getLeftLabel`.
    pub fn label(&self, texts: &TranslationTable) -> String {
        self.ui_name_key
            .as_deref()
            .map_or_else(String::new, |key| translate(texts, key))
    }

    /// C5: the description before the shipped Lua rewrites it: the translation of `UIDescription`; none for a
    /// trait without the key, the empty text for a profession without it.
    pub fn description(&self, texts: &TranslationTable) -> Option<String> {
        match (&self.ui_description_key, self.kind) {
            (Some(key), _) => Some(translate(texts, key)),
            (None, DefinitionKind::Profession) => Some(String::new()),
            (None, DefinitionKind::Trait) => None,
        }
    }

    /// C6: `getRightLabel`: empty for cost 0, `-<cost>` for a positive cost, `+<cost>` for a negative one.
    pub fn right_label(&self) -> String {
        match self.cost {
            0 => String::new(),
            cost if cost > 0 => format!("-{cost}"),
            cost => format!("+{}", cost.unsigned_abs()),
        }
    }

    /// C7: whether this definition's type is in its own list of excluded traits.
    pub fn lists_as_excluded(&self, type_id: &str) -> bool {
        self.mutually_exclusive.iter().any(|t| t == type_id)
    }
}

/// C3: the identifiers of a `;` list, each trimmed and given its namespace; empty pieces are left out.
fn identifiers(value: &str) -> Vec<String> {
    split_list(value)
        .into_iter()
        .map(trim_script)
        .filter(|piece| !piece.is_empty())
        .map(normalise_identifier)
        .collect()
}

/// C5: a key starting with `UI_` gives its text in the interface table (the key itself when missing), with the
/// line break tag made a line end; any other key is its own text.
pub fn translate(texts: &TranslationTable, key: &str) -> String {
    if !key.starts_with(TRANSLATED_KEY_PREFIX) {
        return key.to_owned();
    }
    replace_ignoring_case(texts.text_or_key(key), LINE_BREAK_TAG, "\n")
}

fn replace_ignoring_case(text: &str, tag: &str, replacement: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.to_ascii_lowercase().find(tag) {
        out.push_str(&rest[..at]);
        out.push_str(replacement);
        rest = &rest[at + tag.len()..];
    }
    out.push_str(rest);
    out
}
