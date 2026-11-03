//! One `fixing` block applied onto a fixing (spec fixing.md F1 to F9).

use crate::items::read_number;
use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, legacy_entries};

use super::fixer::{Fixer, read_fixer, read_item_and_uses};

/// F9: the factor on the repaired amount when no entry sets one.
const DEFAULT_CONDITION_MODIFIER: f32 = 1.0;
const REQUIRE_SEPARATOR: char = ';';

/// A repair recipe: which items it repairs and what is used up, merged from its definitions (F9).
#[derive(Debug, Clone, PartialEq)]
pub struct Fixing {
    pub identity: Identity,
    /// F4: `None` when no `Require` entry was ever read, which is not the same as an empty list.
    pub required_items: Option<Vec<String>>,
    /// F7: in order of preference.
    pub fixers: Vec<Fixer>,
    /// F8: an extra item every repair uses.
    pub global_item: Option<Fixer>,
    pub condition_modifier: f32,
}

impl ScriptObject for Fixing {
    fn identity(&self) -> &Identity {
        &self.identity
    }
    fn identity_mut(&mut self) -> &mut Identity {
        &mut self.identity
    }
    fn switches(&self) -> ScriptSwitches {
        // F3: Enabled and DebugOnly are not read for fixings.
        ScriptSwitches::default()
    }
}

impl Fixing {
    /// A fixing no definition was applied to yet.
    pub fn new(module: &str, name: &str) -> Fixing {
        Fixing {
            identity: Identity::new(module, name),
            required_items: None,
            fixers: Vec::new(),
            global_item: None,
            condition_modifier: DEFAULT_CONDITION_MODIFIER,
        }
    }

    /// F2, F9: applies the entries of one block; a value of the wrong shape removes the fixing.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in legacy_entries(block.text) {
            self.apply_entry(key, value)?;
        }
        Ok(())
    }

    /// F2: the keys are case-sensitive; unknown keys are ignored.
    fn apply_entry(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "Require" => self.add_required_items(value),
            "Fixer" => {
                let fixer = read_fixer(value).ok_or_else(|| format!("Fixer = {value} is wrong"))?;
                self.fixers.push(fixer);
            }
            "GlobalItem" => {
                let (item, uses) = read_item_and_uses(value)
                    .ok_or_else(|| format!("GlobalItem = {value} is wrong"))?;
                self.global_item = Some(Fixer {
                    item,
                    uses,
                    skills: None,
                });
            }
            "ConditionModifier" => {
                self.condition_modifier = read_number(value)
                    .ok_or_else(|| format!("ConditionModifier = {value} is not a number"))?;
            }
            _ => {}
        }
        Ok(())
    }

    /// F4: every piece between semicolons, trimmed, as written.
    fn add_required_items(&mut self, value: &str) {
        let list = self.required_items.get_or_insert_with(Vec::new);
        list.extend(
            value
                .split(REQUIRE_SEPARATOR)
                .map(|piece| crate::script::trim_script(piece).to_owned()),
        );
    }

    /// F10: the fixing lists this item type as required.
    pub fn requires(&self, item_full_type: &str) -> bool {
        self.required_items
            .as_ref()
            .is_some_and(|items| items.iter().any(|i| i == item_full_type))
    }
}
