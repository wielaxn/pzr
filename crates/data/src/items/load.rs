//! Reading every item of the base game and the enabled mods (spec: data.scripts.order.001,
//! data.items.parse.001, data.items.override.001; item-derived-properties.md R1 to R4, D16, D17).

use std::collections::{HashMap, HashSet};

use crate::DataError;
use crate::script::{
    Block, DefinitionOrigin, ScriptFile, ScriptSource, clean_script_text, modules_of_file,
    read_all_script_files, trim_script,
};

use super::catalog::{ItemCatalog, ItemLoad, LoadProblem};
use super::item::{ItemScript, MODULE_SEPARATOR, Registration};
use super::merge::{Rejection, apply_definition};
use super::models::ModelIndex;
use crate::hashing::{registry_ids, script_version};

const ITEM_KIND: &str = "item";
const MODEL_KIND: &str = "model";
/// Rule 5: every occurrence of this lowercase text is removed from an item header to give its name.
const ITEM_WORD: &str = "item";
const STATIC_MODEL_KEY: &str = "staticmodel";
const WORLD_STATIC_MODEL_KEY: &str = "worldstaticmodel";

/// Reads all script files of the sources (base game first, then mods in enabled order) from disk.
pub fn load_items(sources: &[ScriptSource]) -> Result<ItemLoad, DataError> {
    let mut reader = ItemReader::default();
    let problems =
        read_all_script_files(sources, |module, origin| reader.read_module(module, origin))?;
    reader.problems.extend(problems);
    Ok(reader.finish())
}

/// The item name of an `item` header (rule 5): every lowercase `item` removed, then trimmed.
pub fn item_name_of_header(header: &str) -> String {
    trim_script(&header.replace(ITEM_WORD, "")).to_owned()
}

/// Collects item definitions file by file, in load order.
#[derive(Debug, Default)]
pub struct ItemReader {
    items: Vec<ItemScript>,
    by_full_type: HashMap<String, usize>,
    removed: HashSet<String>,
    models: ModelIndex,
    stopped: bool,
    problems: Vec<LoadProblem>,
}

impl ItemReader {
    /// Reads one script file's text (for tests and single-file use; [`load_items`] reads whole installs). Files
    /// must be given in load order; after an unclosed block nothing more is read (rule 12).
    pub fn read_file(&mut self, file: &ScriptFile, text: &str) {
        if self.stopped {
            return;
        }
        let cleaned = clean_script_text(text);
        let file_name = file.reported_name();
        let origin = DefinitionOrigin {
            source_id: &file.source_id,
            file_name: &file_name,
        };
        match modules_of_file(&cleaned, file) {
            Ok(modules) => modules
                .iter()
                .for_each(|module| self.read_module(module, origin)),
            Err(problem) => {
                self.stopped = true;
                self.problems.push(problem);
            }
        }
    }

    /// Rules 7 and 8: items go in the module they appear in; model names are noted for D16.
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let module_name = module.name();
        self.models.note_module(module_name);
        for block in module.children() {
            match block.kind() {
                ITEM_KIND => self.read_definition(module_name, block, origin),
                MODEL_KIND => self.models.note_model(module_name, block.name()),
                _ => {}
            }
        }
    }

    fn read_definition(&mut self, module: &str, block: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let name = item_name_of_header(block.header);
        let full_type = format!("{module}{MODULE_SEPARATOR}{name}");
        let index = self.item_slot(&full_type, module, &name);
        if self.removed.contains(&full_type) {
            return;
        }
        if let Err(rejection) = apply_definition(&mut self.items[index], block, origin) {
            self.remove_item(full_type, origin.file_name, rejection);
        }
    }

    fn item_slot(&mut self, full_type: &str, module: &str, name: &str) -> usize {
        if let Some(&index) = self.by_full_type.get(full_type) {
            return index;
        }
        self.items.push(ItemScript::new(module, name));
        self.by_full_type
            .insert(full_type.to_owned(), self.items.len() - 1);
        self.items.len() - 1
    }

    /// The first failing value removes the item with every definition, earlier and later (rule M6).
    fn remove_item(&mut self, full_type: String, file_name: &str, rejection: Rejection) {
        self.problems.push(LoadProblem::ItemRemoved {
            full_type: full_type.clone(),
            file_name: file_name.to_owned(),
            key: rejection.key,
            value: rejection.value,
        });
        self.removed.insert(full_type);
    }

    /// Registers the items: registry ids over every full type seen (R1), script versions (R3) and model names
    /// (D16, D17); removed, obsolete, disabled and debug-only items are left out of the catalog.
    pub fn finish(self) -> ItemLoad {
        let full_types: Vec<String> = self.items.iter().map(ItemScript::full_type).collect();
        let seen: Vec<&str> = full_types.iter().map(String::as_str).collect();
        let ids = registry_ids(&seen);
        let mut registered = Vec::new();
        for ((mut item, full_type), id) in self.items.into_iter().zip(&full_types).zip(ids) {
            if self.removed.contains(full_type) || !item.is_registered() {
                continue;
            }
            item.registration = registration_of(&item, full_type, id, &self.models);
            item.recipe_values.researchable = item.researchable_recipes_from_keys().to_vec();
            registered.push(item);
        }
        ItemLoad {
            catalog: ItemCatalog::new(registered),
            problems: self.problems,
            registry_len: u32::try_from(full_types.len()).unwrap_or(u32::MAX),
        }
    }
}

fn registration_of(
    item: &ItemScript,
    full_type: &str,
    registry_id: u32,
    models: &ModelIndex,
) -> Registration {
    let resolve = |key: &str| {
        item.raw_text_of_key(key)
            .and_then(|written| models.resolve(item.module(), written))
    };
    Registration {
        registry_id,
        script_version: script_version(full_type, item.bodies()),
        static_model: resolve(STATIC_MODEL_KEY),
        world_static_model: resolve(WORLD_STATIC_MODEL_KEY),
    }
}
