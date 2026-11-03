//! `fluidFilter` scripts: a white or black list of fluids and fluid categories (spec unused-kinds.md L4, L5).

use crate::fluids::FluidCatalog;
use crate::fluids::category_index;
use crate::items::read_boolean;
use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, nested_entries, trim_script};
use crate::small_kinds::SmallScript;

const LIST_SEPARATOR: char = '/';
const WHITELIST_WORD: &str = "whitelist";

/// The fluids and categories a filter names, and whether it lets them through or keeps them out.
#[derive(Debug, Clone, PartialEq)]
pub struct FluidFilterSettings {
    pub fluids: Vec<String>,
    pub categories: Vec<String>,
    /// True for a white list (the default).
    pub is_white_list: bool,
}

impl Default for FluidFilterSettings {
    fn default() -> Self {
        FluidFilterSettings {
            fluids: Vec::new(),
            categories: Vec::new(),
            is_white_list: true,
        }
    }
}

impl FluidFilterSettings {
    /// L4: one key. `fluid` and `category` are `/` lists (pieces trimmed, duplicates dropped); `filterType`,
    /// `whitelist` and `blacklist` set the kind, the last one read winning. Returns whether the key is known.
    pub fn apply_entry(&mut self, key: &str, value: &str) -> bool {
        match key.to_ascii_lowercase().as_str() {
            "fluid" => add_pieces(&mut self.fluids, value),
            "category" => add_pieces(&mut self.categories, value),
            "filtertype" => self.is_white_list = value.eq_ignore_ascii_case(WHITELIST_WORD),
            "whitelist" => self.is_white_list = read_boolean(value),
            "blacklist" => self.is_white_list = !read_boolean(value),
            _ => return false,
        }
        true
    }

    /// L4: the `fluids { ... }` and `categories { ... }` child blocks hold entries without `=`.
    pub fn apply_children(&mut self, block: &Block<'_>) {
        for child in block.children() {
            let list = match child.kind().to_ascii_lowercase().as_str() {
                "fluids" => &mut self.fluids,
                "categories" => &mut self.categories,
                _ => continue,
            };
            for entry in child.entries().filter(|e| !e.contains('=')) {
                add_pieces(list, entry);
            }
        }
    }

    /// L5: exactly one fluid and no category.
    pub fn is_single_fluid(&self) -> bool {
        self.fluids.len() == 1 && self.categories.is_empty()
    }

    /// L5: the fluid names and category names that are not known (an unknown name makes the world fail).
    pub fn unknown_names(&self, fluids: &FluidCatalog) -> Vec<String> {
        let unknown_fluids = self.fluids.iter().filter(|f| fluids.fluid(f).is_none());
        let unknown_categories = self
            .categories
            .iter()
            .filter(|c| category_index(c).is_none());
        unknown_fluids.chain(unknown_categories).cloned().collect()
    }
}

fn add_pieces(list: &mut Vec<String>, value: &str) {
    for piece in value.split(LIST_SEPARATOR).map(trim_script) {
        if !list.iter().any(|p| p == piece) {
            list.push(piece.to_owned());
        }
    }
}

/// A named fluid filter.
#[derive(Debug, Clone, PartialEq)]
pub struct FluidFilter {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    pub settings: FluidFilterSettings,
}

impl ScriptObject for FluidFilter {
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

impl SmallScript for FluidFilter {
    const KIND: &'static str = "fluidFilter";

    fn new(module: &str, name: &str) -> FluidFilter {
        FluidFilter {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            settings: FluidFilterSettings::default(),
        }
    }

    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in nested_entries(block).filter(|(_, value)| !value.is_empty()) {
            if !self.switches.apply(key, value) {
                self.settings.apply_entry(key, value);
            }
        }
        self.settings.apply_children(block);
        Ok(())
    }
}
