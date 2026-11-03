//! Collecting the definitions of one block kind whose scripts keep a record per good definition (spec ragdolls.md
//! G1 to G3, G6, G9, G10, P1, P3).
//!
//! Unlike most kinds, a script left out of the table (disabled, debug only, or failed) still adds its records, and
//! every block of the module counts toward the hash order, so these kinds keep every script until the end.

use std::collections::HashMap;

use crate::hashing::in_hash_order;
use crate::script::{
    Block, DefinitionOrigin, Entry, Identity, LoadProblem, ScriptSwitches, name_without_kind_word,
    read_generic_block, split_entry,
};

/// One script of a kind: its identity, whether it stays in the game's table, and the records its good definitions
/// added (G9: one per definition, in definition order).
#[derive(Debug, Clone)]
pub struct CollectedScript<R> {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    /// G3: reading one of its definitions failed.
    pub failed: bool,
    pub records: Vec<R>,
}

impl<R> CollectedScript<R> {
    /// G3: the script is in the table (a lookup by name finds it).
    pub fn is_in_table(&self) -> bool {
        self.switches.is_listed() && !self.failed
    }
}

/// The scripts of one kind in the order they were first met.
pub struct Collector<R> {
    kind: &'static str,
    modules: Vec<String>,
    scripts: Vec<CollectedScript<R>>,
    slots: HashMap<String, usize>,
    problems: Vec<LoadProblem>,
}

impl<R> Collector<R> {
    pub fn new(kind: &'static str) -> Collector<R> {
        Collector {
            kind,
            modules: Vec::new(),
            scripts: Vec::new(),
            slots: HashMap::new(),
            problems: Vec::new(),
        }
    }

    /// Reads the blocks of this kind in one module block. G1: the name is the header with the kind word removed
    /// everywhere. `read` turns the name and the text of one definition into its record.
    pub fn read_module(
        &mut self,
        module: &Block<'_>,
        origin: DefinitionOrigin<'_>,
        read: impl Fn(&str, &str, &mut ScriptSwitches) -> Result<R, String>,
    ) {
        let module_name = module.name();
        if !self.modules.iter().any(|m| m == module_name) {
            self.modules.push(module_name.to_owned());
        }
        let kind = self.kind;
        for block in module.children().filter(|b| b.kind() == kind) {
            let name = name_without_kind_word(block.header, kind);
            self.define(module_name, &name, block.text, origin, &read);
        }
    }

    fn define(
        &mut self,
        module: &str,
        name: &str,
        text: &str,
        origin: DefinitionOrigin<'_>,
        read: &impl Fn(&str, &str, &mut ScriptSwitches) -> Result<R, String>,
    ) {
        let full_name = format!("{module}.{name}");
        let slot = *self.slots.entry(full_name.clone()).or_insert_with(|| {
            self.scripts.push(CollectedScript {
                identity: Identity::new(module, name),
                switches: ScriptSwitches::default(),
                failed: false,
                records: Vec::new(),
            });
            self.scripts.len() - 1
        });
        let script = &mut self.scripts[slot];
        script.identity.add_definition(origin, text);
        match read(name, text, &mut script.switches) {
            Ok(record) => script.records.push(record),
            Err(reason) => {
                script.failed = true;
                self.problems.push(LoadProblem::ScriptRemoved {
                    kind: self.kind,
                    full_name,
                    file_name: origin.file_name.to_owned(),
                    reason,
                });
            }
        }
    }

    /// G10, P3: every script, modules in the order first met and within a module the hash order of all its
    /// names (N counts every block, disabled and failed ones too).
    pub fn finish(self) -> (Vec<CollectedScript<R>>, Vec<LoadProblem>) {
        let mut waiting: Vec<Option<CollectedScript<R>>> =
            self.scripts.into_iter().map(Some).collect();
        let mut visited = Vec::with_capacity(waiting.len());
        for module in &self.modules {
            let in_module: Vec<usize> = (0..waiting.len())
                .filter(|&i| {
                    waiting[i]
                        .as_ref()
                        .is_some_and(|s| s.identity.module == *module)
                })
                .collect();
            let names: Vec<&str> = in_module
                .iter()
                .filter_map(|&i| waiting[i].as_ref().map(|s| s.identity.name.as_str()))
                .collect();
            let order = in_hash_order(&names);
            for position in order {
                visited.extend(waiting[in_module[position]].take());
            }
        }
        (visited, self.problems)
    }
}

/// G6: the entries of one definition's block text, each cut at every `=`. The key is the first piece and the
/// value the second, both trimmed. An entry with no `=`, or with nothing after it, fails the script. The two
/// common switches (`enabled`, `debugOnly`) are applied first, ignoring the key's case.
pub fn read_entries(
    text: &str,
    switches: &mut ScriptSwitches,
    mut each: impl FnMut(&str, &str) -> Result<(), String>,
) -> Result<(), String> {
    let block = read_generic_block(text).ok_or("the definition holds no block")?;
    for raw in block.entries() {
        match split_entry(raw) {
            Entry::NoValue(key) => return Err(format!("entry {key} has no value")),
            Entry::KeyValue { key, value } => {
                switches.apply(key, value);
                each(key, value)?;
            }
        }
    }
    Ok(())
}
