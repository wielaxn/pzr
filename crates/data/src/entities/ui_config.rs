//! The `UiConfig` component: which skin and entity style an entity's window uses (spec entity-components.md C2).

use crate::script::{Block, nested_entries};

/// A skin and entity style name, kept as written (no check that they exist).
#[derive(Debug, Clone, PartialEq)]
pub struct UiConfig {
    pub skin_name: Option<String>,
    pub entity_style: Option<String>,
    /// `uiEnabled`: true unless the entry says something other than `true`.
    pub ui_enabled: bool,
}

impl Default for UiConfig {
    fn default() -> Self {
        UiConfig {
            skin_name: None,
            entity_style: None,
            ui_enabled: true,
        }
    }
}

impl UiConfig {
    /// C2: keys compare ignoring case; a non-empty key and value are needed. Child blocks are ignored.
    pub fn apply_block(&mut self, block: &Block<'_>) {
        for (key, value) in nested_entries(block).filter(|(_, value)| !value.is_empty()) {
            match key.to_ascii_lowercase().as_str() {
                "xuiskin" => self.skin_name = Some(value.to_owned()),
                "entitystyle" => self.entity_style = Some(value.to_owned()),
                "uienabled" => self.ui_enabled = value.eq_ignore_ascii_case("true"),
                _ => {}
            }
        }
    }
}
