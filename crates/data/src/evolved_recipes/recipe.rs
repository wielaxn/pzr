//! One `evolvedrecipe` block applied onto a recipe (spec evolved-recipes.md E1 to E8).

use crate::items::{read_integer, read_number};
use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, legacy_entries};
use crate::tables::TranslationTable;

const MODULE_SEPARATOR: char = '.';

/// An item that joined a recipe (L6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinedItem {
    pub module: String,
    /// The item's name without its module; the recipe holds one entry per name.
    pub name: String,
    /// L2: how much of the recipe's capacity the item uses.
    pub use_amount: i32,
    /// L2: the entry is marked cooked.
    pub cooked: bool,
}

impl JoinedItem {
    /// `<module>.<name>`.
    pub fn full_type(&self) -> String {
        format!("{}{MODULE_SEPARATOR}{}", self.module, self.name)
    }
}

/// A recipe that makes a base food item into another by adding ingredients, merged from its definitions (E8).
#[derive(Debug, Clone, PartialEq)]
pub struct EvolvedRecipe {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    /// The item the recipe starts from, as written; never checked against the items.
    pub base_item: Option<String>,
    /// The item the recipe makes, as written.
    pub result_item: Option<String>,
    /// The `Name` text, when the recipe has one.
    pub name_text: Option<String>,
    pub max_items: i32,
    pub minimum_water: f32,
    pub cookable: bool,
    pub add_ingredient_if_cooked: bool,
    pub can_add_spices_empty: bool,
    pub hidden: bool,
    pub allow_frozen: bool,
    pub add_ingredient_sound: Option<String>,
    /// The `Template` text; items may name the recipe by it (L5).
    pub template: Option<String>,
    /// The joined items in list order (O-E2).
    pub items: Vec<JoinedItem>,
}

impl ScriptObject for EvolvedRecipe {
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

impl EvolvedRecipe {
    /// E4: a recipe that sets nothing.
    pub fn new(module: &str, name: &str) -> EvolvedRecipe {
        EvolvedRecipe {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            base_item: None,
            result_item: None,
            name_text: None,
            max_items: 0,
            minimum_water: 0.0,
            cookable: false,
            add_ingredient_if_cooked: false,
            can_add_spices_empty: false,
            hidden: false,
            allow_frozen: false,
            add_ingredient_sound: None,
            template: None,
            items: Vec::new(),
        }
    }

    /// E2, E3, E8: applies the entries of one block; a value of the wrong shape removes the recipe (E6).
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in legacy_entries(block.text) {
            if self.switches.apply(key, value) {
                continue;
            }
            self.apply_entry(key, value)?;
        }
        Ok(())
    }

    /// E3: the keys are case-sensitive; unknown keys are ignored.
    fn apply_entry(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "BaseItem" => self.base_item = Some(value.to_owned()),
            "ResultItem" => self.result_item = Some(value.to_owned()),
            "Name" => self.name_text = Some(value.to_owned()),
            "MaxItems" => {
                self.max_items = read_integer(value)
                    .ok_or_else(|| format!("MaxItems = {value} is not an integer"))?;
            }
            "MinimumWater" => {
                self.minimum_water = read_number(value)
                    .ok_or_else(|| format!("MinimumWater = {value} is not a number"))?;
            }
            "Cookable" => self.cookable = true,
            "AddIngredientIfCooked" => self.add_ingredient_if_cooked = is_true(value),
            "CanAddSpicesEmpty" => self.can_add_spices_empty = is_true(value),
            "IsHidden" => self.hidden = is_true(value),
            "AllowFrozenItem" => self.allow_frozen = is_true(value),
            "AddIngredientSound" => {
                self.add_ingredient_sound = (!value.is_empty()).then(|| value.to_owned());
            }
            "Template" => self.template = Some(value.to_owned()),
            _ => {}
        }
        Ok(())
    }

    /// The template items may name the recipe by: its `Template` text, else its own name (E3, E4).
    pub fn template_name(&self) -> &str {
        self.template.as_deref().unwrap_or(&self.identity.name)
    }

    /// `getUntranslatedName`: the block name.
    pub fn block_name(&self) -> &str {
        &self.identity.name
    }

    /// `getOriginalname`: the `Name` text, else the block name (E4).
    pub fn original_name(&self) -> &str {
        self.name_text.as_deref().unwrap_or(&self.identity.name)
    }

    /// E5: `getName`: the original name looked up whole as a key of the English recipe names, else itself.
    pub fn display_name<'a>(&'a self, recipe_names: &'a TranslationTable) -> &'a str {
        recipe_names.text_or_key(self.original_name())
    }

    /// E3: `getResultItem`: the result item without its module, when the recipe has a result item.
    pub fn result_item_name(&self) -> Option<&str> {
        let full = self.result_item.as_deref()?;
        Some(full.split(MODULE_SEPARATOR).nth(1).unwrap_or(full))
    }
}

/// E3: true exactly when the text equals `true` ignoring case.
fn is_true(value: &str) -> bool {
    value.eq_ignore_ascii_case("true")
}
