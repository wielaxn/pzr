//! Resolving the model names of `StaticModel` and `WorldStaticModel` against the `model` blocks of all modules
//! (spec: item-derived-properties.md D16, D17).

use std::collections::HashMap;

/// Module shown when no module has the model (D16.5).
const UNKNOWN_MODULE: &str = "???";
/// Name shown for a model whose name is defined more than once in its module (D17).
const LOST_MODEL_NAME: &str = "null";

/// Every module met while reading files, in first-met order, with how often each model name is defined in it.
#[derive(Debug, Clone, Default)]
pub struct ModelIndex {
    modules: Vec<String>,
    definitions: HashMap<String, HashMap<String, u32>>,
}

impl ModelIndex {
    /// Notes that a module block was met (D16.4 orders modules by first meeting).
    pub fn note_module(&mut self, module: &str) {
        if !self.definitions.contains_key(module) {
            self.modules.push(module.to_owned());
            self.definitions.insert(module.to_owned(), HashMap::new());
        }
    }

    /// Notes one `model <name>` block of a module.
    pub fn note_model(&mut self, module: &str, name: &str) {
        self.note_module(module);
        if let Some(names) = self.definitions.get_mut(module) {
            *names.entry(name.to_owned()).or_default() += 1;
        }
    }

    /// D16 and D17: the shown model of an item in `item_module` whose key says `written`; `None` when blank.
    pub fn resolve(&self, item_module: &str, written: &str) -> Option<String> {
        let name = crate::script::trim_script(written);
        if name.is_empty() {
            return None;
        }
        if name.contains('.') {
            return Some(name.to_owned());
        }
        let defining_module = self
            .defines(item_module, name)
            .then_some(item_module)
            .or_else(|| {
                self.modules
                    .iter()
                    .map(String::as_str)
                    .find(|m| self.defines(m, name))
            });
        Some(match defining_module {
            Some(module) if self.count(module, name) > 1 => format!("{module}.{LOST_MODEL_NAME}"),
            Some(module) => format!("{module}.{name}"),
            None => format!("{UNKNOWN_MODULE}.{name}"),
        })
    }

    fn count(&self, module: &str, name: &str) -> u32 {
        self.definitions
            .get(module)
            .and_then(|names| names.get(name))
            .copied()
            .unwrap_or(0)
    }

    fn defines(&self, module: &str, name: &str) -> bool {
        self.count(module, name) > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> ModelIndex {
        let mut index = ModelIndex::default();
        index.note_module("Mine");
        index.note_model("Base", "Shared");
        index.note_model("Other", "Shared");
        index.note_model("Other", "OnlyOther");
        index.note_model("Mine", "Own");
        index.note_model("Base", "Twice");
        index.note_model("Base", "Twice");
        index
    }

    #[test]
    fn own_module_first_then_first_met_module_then_unknown() {
        let index = index();
        assert_eq!(index.resolve("Mine", "Own").as_deref(), Some("Mine.Own"));
        assert_eq!(
            index.resolve("Mine", "Shared").as_deref(),
            Some("Base.Shared")
        );
        assert_eq!(
            index.resolve("Other", "Shared").as_deref(),
            Some("Other.Shared")
        );
        assert_eq!(
            index.resolve("Mine", "Nowhere").as_deref(),
            Some("???.Nowhere")
        );
    }

    #[test]
    fn dotted_names_are_kept_and_blank_names_give_nothing() {
        let index = index();
        assert_eq!(index.resolve("Mine", "X.Y").as_deref(), Some("X.Y"));
        assert_eq!(index.resolve("Mine", "  "), None);
    }

    #[test]
    fn a_name_defined_twice_in_its_module_is_lost() {
        assert_eq!(
            index().resolve("Mine", "Twice").as_deref(),
            Some("Base.null")
        );
    }

    #[test]
    fn names_compare_case_sensitively() {
        assert_eq!(index().resolve("Mine", "own").as_deref(), Some("???.own"));
    }
}
