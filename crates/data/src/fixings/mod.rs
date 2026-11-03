//! Fixing scripts (spec `spec/data/fixing.md`): `fixing` blocks merged into repair recipes, listed in hash order.
//!
//! [`FixingReader::read_module`] takes the module blocks of every script file in load order;
//! [`FixingReader::finish`] gives the [`FixingCatalog`] (F11), which answers which fixings repair an item (F10).

mod fixer;
mod fixing;

pub use fixer::{Fixer, FixerSkill};
pub use fixing::Fixing;

use crate::script::{Block, DefinitionOrigin, LoadProblem, ScriptRegistry, name_without_kind_word};

const FIXING_KIND: &str = "fixing";

/// A fixing has no required item list, so asking which fixings repair any item fails (F10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixingWithoutRequiredItems;

/// The loaded fixings in list order (F11).
#[derive(Debug, Clone, Default)]
pub struct FixingCatalog {
    pub fixings: Vec<Fixing>,
    pub problems: Vec<LoadProblem>,
}

impl FixingCatalog {
    /// F10: the fixings, in list order, that require this item type. Fails when any loaded fixing has no
    /// required item list, whatever the item.
    pub fn fixes_for(
        &self,
        item_full_type: &str,
    ) -> Result<Vec<&Fixing>, FixingWithoutRequiredItems> {
        if self.fixings.iter().any(|f| f.required_items.is_none()) {
            return Err(FixingWithoutRequiredItems);
        }
        Ok(self
            .fixings
            .iter()
            .filter(|f| f.requires(item_full_type))
            .collect())
    }
}

/// Collects fixing definitions in load order.
pub struct FixingReader {
    registry: ScriptRegistry<Fixing>,
}

impl Default for FixingReader {
    fn default() -> Self {
        FixingReader {
            registry: ScriptRegistry::new(FIXING_KIND),
        }
    }
}

impl FixingReader {
    /// Reads the `fixing` blocks of one module block.
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let module_name = module.name();
        self.registry.note_module(module_name);
        for block in module.children().filter(|b| b.kind() == FIXING_KIND) {
            let name = name_without_kind_word(block.header, FIXING_KIND);
            self.registry.define(
                (module_name, &name),
                block.text,
                origin,
                || Fixing::new(module_name, &name),
                |fixing| fixing.apply_block(block),
            );
        }
    }

    /// The fixings that loaded, in list order.
    pub fn finish(self) -> FixingCatalog {
        let (fixings, problems) = self.registry.finish();
        FixingCatalog { fixings, problems }
    }
}

#[cfg(test)]
mod tests;
