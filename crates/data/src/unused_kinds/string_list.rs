//! `stringList` scripts (spec unused-kinds.md L1).

use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, trim_script};
use crate::small_kinds::SmallScript;

/// A named list of words.
#[derive(Debug, Clone, PartialEq)]
pub struct StringList {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    pub values: Vec<String>,
}

impl ScriptObject for StringList {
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

impl SmallScript for StringList {
    const KIND: &'static str = "stringList";

    fn new(module: &str, name: &str) -> StringList {
        StringList {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            values: Vec::new(),
        }
    }

    /// L1: a repeated definition replaces the values. Each entry is trimmed; blank entries are skipped and an
    /// entry equal to an earlier one is dropped. An entry holding `=` is kept whole, unless it is one of the two
    /// switches.
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        if self.identity.bodies.len() > 1 {
            self.values.clear();
        }
        for entry in block.entries().map(trim_script).filter(|e| !e.is_empty()) {
            if self.is_switch_entry(entry) || self.values.iter().any(|v| v == entry) {
                continue;
            }
            self.values.push(entry.to_owned());
        }
        Ok(())
    }
}

impl StringList {
    fn is_switch_entry(&mut self, entry: &str) -> bool {
        match entry.split_once('=') {
            Some((key, value)) => self.switches.apply(trim_script(key), trim_script(value)),
            None => false,
        }
    }
}
