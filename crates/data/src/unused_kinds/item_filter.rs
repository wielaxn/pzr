//! `itemFilter` scripts: a white list with an optional black list of items (spec unused-kinds.md L2, L3).

use crate::items::{ItemScript, normalise_identifier};
use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, nested_entries, trim_script};
use crate::small_kinds::SmallScript;

/// The separator inside a list value.
const LIST_SEPARATOR: char = '/';

/// The three ways an item can be named in a list (L2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ItemList {
    /// Full item types.
    pub items: Vec<String>,
    /// Item type names such as `Food`.
    pub types: Vec<String>,
    /// Tag names without module.
    pub tags: Vec<String>,
}

impl ItemList {
    fn is_empty(&self) -> bool {
        self.items.is_empty() && self.types.is_empty() && self.tags.is_empty()
    }

    /// L3: the item's full type is in `items`, or its type is in `types`, or one of its tags is in `tags`.
    fn contains(&self, item: &ItemScript) -> bool {
        self.items.contains(&item.full_type())
            || self
                .types
                .iter()
                .any(|t| item.is_type(&normalise_identifier(t)))
            || self
                .tags
                .iter()
                .any(|t| item.has_tag(&normalise_identifier(t)))
    }

    fn list_for(&mut self, name: &str) -> Option<&mut Vec<String>> {
        match name.to_ascii_lowercase().as_str() {
            "items" => Some(&mut self.items),
            "types" => Some(&mut self.types),
            "tags" => Some(&mut self.tags),
            _ => None,
        }
    }

    /// L2: the value is cut at `/`, each piece trimmed, a piece already in the list is not added again.
    fn add_pieces(list: &mut Vec<String>, value: &str) {
        for piece in value.split(LIST_SEPARATOR).map(trim_script) {
            if !list.iter().any(|p| p == piece) {
                list.push(piece.to_owned());
            }
        }
    }

    /// L2: the keys `items`, `types`, `tags` and the child blocks of the same names (entries without `=`).
    fn read(&mut self, block: &Block<'_>, switches: Option<&mut ScriptSwitches>) {
        let mut switches = switches;
        for (key, value) in nested_entries(block).filter(|(_, value)| !value.is_empty()) {
            if switches.as_mut().is_some_and(|s| s.apply(key, value)) {
                continue;
            }
            if let Some(list) = self.list_for(key) {
                Self::add_pieces(list, value);
            }
        }
        for child in block.children() {
            let Some(list) = self.list_for(child.kind()) else {
                continue;
            };
            for entry in child.entries().filter(|e| !e.contains('=')) {
                Self::add_pieces(list, entry);
            }
        }
    }
}

/// A filter that lets some items through.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemFilter {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    pub white_list: ItemList,
    pub black_list: ItemList,
}

impl ScriptObject for ItemFilter {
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

impl SmallScript for ItemFilter {
    const KIND: &'static str = "itemFilter";

    fn new(module: &str, name: &str) -> ItemFilter {
        ItemFilter {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            white_list: ItemList::default(),
            black_list: ItemList::default(),
        }
    }

    /// L2: the filter's own keys and child blocks go to the white list; a `blacklist` child block is read with
    /// the same rules into the black list.
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        self.white_list.read(block, Some(&mut self.switches));
        for child in block
            .children()
            .filter(|c| c.kind().eq_ignore_ascii_case("blacklist"))
        {
            self.black_list.read(child, None);
        }
        Ok(())
    }
}

impl ItemFilter {
    /// L3: false when the black list has the item; otherwise true when the white list is empty, else true
    /// exactly when the white list has the item.
    pub fn allows_item(&self, item: &ItemScript) -> bool {
        if self.black_list.contains(item) {
            return false;
        }
        self.white_list.is_empty() || self.white_list.contains(item)
    }
}
