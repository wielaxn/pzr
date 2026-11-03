//! Timed action scripts (spec `spec/data/timed-actions.md`): `timedAction` blocks merged into the animation, sound
//! and effort settings that crafting actions use, listed in hash order.
//!
//! [`TimedActionReader::read_module`] takes the module blocks of every script file in load order;
//! [`TimedActionReader::finish`] gives the [`TimedActionCatalog`] (T8).

mod action;

pub use action::{METABOLICS_NAMES, SoundTime, TimedAction};

use crate::script::{Block, DefinitionOrigin, LoadProblem, ScriptRegistry, name_without_kind_word};

const TIMED_ACTION_KIND: &str = "timedAction";

/// The loaded timed actions in list order (T8).
#[derive(Debug, Clone, Default)]
pub struct TimedActionCatalog {
    pub actions: Vec<TimedAction>,
    pub problems: Vec<LoadProblem>,
}

impl TimedActionCatalog {
    /// The action of this full type (`Base.CraftWeapon2H`).
    pub fn get(&self, full_type: &str) -> Option<&TimedAction> {
        self.actions.iter().find(|a| a.full_type() == full_type)
    }
}

/// Collects timed action definitions in load order.
pub struct TimedActionReader {
    registry: ScriptRegistry<TimedAction>,
}

impl Default for TimedActionReader {
    fn default() -> Self {
        TimedActionReader {
            registry: ScriptRegistry::new(TIMED_ACTION_KIND),
        }
    }
}

impl TimedActionReader {
    /// Reads the `timedAction` blocks of one module block.
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let module_name = module.name();
        self.registry.note_module(module_name);
        for block in module.children().filter(|b| b.kind() == TIMED_ACTION_KIND) {
            let name = name_without_kind_word(block.header, TIMED_ACTION_KIND);
            self.registry.define(
                (module_name, &name),
                block.text,
                origin,
                || TimedAction::new(module_name, &name),
                |action| action.apply_block(block),
            );
        }
    }

    /// The actions that loaded, in list order.
    pub fn finish(self) -> TimedActionCatalog {
        let (actions, problems) = self.registry.finish();
        TimedActionCatalog { actions, problems }
    }
}

#[cfg(test)]
mod tests;
