//! `uniquerecipe` scripts, read in the old `Key:Value` style (spec unused-kinds.md L6).

use crate::items::read_integer;
use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, trim_script};
use crate::small_kinds::SmallScript;

/// A food recipe made of a base item and added items, with bonuses.
#[derive(Debug, Clone, PartialEq)]
pub struct UniqueRecipe {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    pub base_item: Option<String>,
    pub items: Vec<String>,
    pub hunger_bonus: i32,
    pub happiness_bonus: i32,
    pub boredom_bonus: i32,
}

impl ScriptObject for UniqueRecipe {
    fn identity(&self) -> &Identity {
        &self.identity
    }
    fn identity_mut(&mut self) -> &mut Identity {
        &mut self.identity
    }
    fn switches(&self) -> ScriptSwitches {
        self.switches
    }
}

impl SmallScript for UniqueRecipe {
    const KIND: &'static str = "uniquerecipe";

    fn new(module: &str, name: &str) -> UniqueRecipe {
        UniqueRecipe {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            base_item: None,
            items: Vec::new(),
            hunger_bonus: 0,
            happiness_bonus: 0,
            boredom_bonus: 0,
        }
    }

    /// L6: the text between the braces is cut at `,`; a piece with a `:` is `Key:Value`. Unlike the other kinds'
    /// readers the last piece does not need its comma. A bad number removes the script.
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for piece in body_text(block.text).split(',') {
            let mut parts = piece.split(':');
            let (Some(key), Some(value)) = (parts.next(), parts.next()) else {
                continue;
            };
            self.apply_pair(trim_script(key), trim_script(value))?;
        }
        Ok(())
    }
}

impl UniqueRecipe {
    fn apply_pair(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "BaseRecipeItem" => self.base_item = Some(value.to_owned()),
            "Item" => self.items.push(value.to_owned()),
            "Hunger" => self.hunger_bonus = bonus(key, value)?,
            "Hapiness" => self.happiness_bonus = bonus(key, value)?,
            "Boredom" => self.boredom_bonus = bonus(key, value)?,
            _ => {}
        }
        Ok(())
    }
}

fn bonus(key: &str, value: &str) -> Result<i32, String> {
    read_integer(value).ok_or_else(|| format!("{key}:{value} is not an integer"))
}

/// The block text between its first `{` and last `}`.
fn body_text(text: &str) -> &str {
    let start = text.find('{').map_or(0, |at| at + 1);
    let end = text.rfind('}').unwrap_or(text.len());
    text.get(start..end.max(start)).unwrap_or("")
}
