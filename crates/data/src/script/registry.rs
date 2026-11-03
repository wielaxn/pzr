//! Script objects of one block kind built from their definitions, and the order the game lists them in (spec
//! evolved-recipes.md E6, E8, O-E1; fixing.md F11; timed-actions.md T8; models.md M9; sounds.md S9; craft-recipes.md
//! O1).

use std::collections::{HashMap, HashSet};

use crate::hashing::in_hash_order;

use super::identity::Identity;
use super::reading::{DefinitionOrigin, LoadProblem};
use super::switches::ScriptSwitches;

/// What a script object gives the registry.
pub trait ScriptObject {
    fn identity(&self) -> &Identity;
    fn identity_mut(&mut self) -> &mut Identity;
    fn switches(&self) -> ScriptSwitches;
}

/// The objects of one block kind. Definitions of one module and name apply onto one object; an object whose
/// definition fails to read is removed with all its definitions.
pub struct ScriptRegistry<T> {
    kind: &'static str,
    objects: Vec<T>,
    slots: HashMap<String, usize>,
    removed: HashSet<String>,
    modules: Vec<String>,
    problems: Vec<LoadProblem>,
}

impl<T: ScriptObject> ScriptRegistry<T> {
    /// An empty registry for blocks of this kind word (used in load problems).
    pub fn new(kind: &'static str) -> Self {
        ScriptRegistry {
            kind,
            objects: Vec::new(),
            slots: HashMap::new(),
            removed: HashSet::new(),
            modules: Vec::new(),
            problems: Vec::new(),
        }
    }

    /// Notes that a module block was met: lists put modules in the order they were first met.
    pub fn note_module(&mut self, module: &str) {
        if !self.modules.iter().any(|m| m == module) {
            self.modules.push(module.to_owned());
        }
    }

    /// Applies one definition (`body` is the block text) onto the object of `module` and `name`, creating it
    /// with `create` the first time. A failure removes the object, earlier and later definitions included.
    pub fn define(
        &mut self,
        (module, name): (&str, &str),
        body: &str,
        origin: DefinitionOrigin<'_>,
        create: impl FnOnce() -> T,
        apply: impl FnOnce(&mut T) -> Result<(), String>,
    ) {
        let full_name = format!("{module}.{name}");
        if self.removed.contains(&full_name) {
            return;
        }
        let slot = match self.slots.get(&full_name) {
            Some(&slot) => slot,
            None => {
                self.objects.push(create());
                self.slots.insert(full_name.clone(), self.objects.len() - 1);
                self.objects.len() - 1
            }
        };
        let object = &mut self.objects[slot];
        object.identity_mut().add_definition(origin, body);
        if let Err(reason) = apply(object) {
            self.problems.push(LoadProblem::ScriptRemoved {
                kind: self.kind,
                full_name: full_name.clone(),
                file_name: origin.file_name.to_owned(),
                reason,
            });
            self.removed.insert(full_name);
        }
    }

    /// Runs a second loading step on every object that is still there, after all definitions were applied
    /// (vehicles V9: the numbers are finished once every definition is read). A failure removes the object like
    /// a failed definition does.
    pub fn settle(&mut self, mut step: impl FnMut(&mut T) -> Result<(), String>) {
        for object in &mut self.objects {
            let full_name = object.identity().full_name();
            if self.removed.contains(&full_name) {
                continue;
            }
            if let Err(reason) = step(object) {
                self.problems.push(LoadProblem::ScriptRemoved {
                    kind: self.kind,
                    full_name: full_name.clone(),
                    file_name: object.identity().file_name.clone(),
                    reason,
                });
                self.removed.insert(full_name);
            }
        }
    }

    /// The listed objects in the game's order: modules as first met, within a module the names in hash order
    /// with N the number of listed objects of the module.
    pub fn finish(self) -> (Vec<T>, Vec<LoadProblem>) {
        let removed = self.removed;
        let mut waiting: Vec<Option<T>> = self
            .objects
            .into_iter()
            .map(|object| {
                let gone = removed.contains(&object.identity().full_name());
                (!gone && object.switches().is_listed()).then_some(object)
            })
            .collect();
        let mut listed = Vec::new();
        for module in &self.modules {
            let in_module: Vec<usize> = (0..waiting.len())
                .filter(|&i| {
                    waiting[i]
                        .as_ref()
                        .is_some_and(|o| o.identity().module == *module)
                })
                .collect();
            let names: Vec<String> = in_module
                .iter()
                .filter_map(|&i| waiting[i].as_ref().map(|o| o.identity().name.clone()))
                .collect();
            for position in in_hash_order(&names) {
                listed.extend(waiting[in_module[position]].take());
            }
        }
        (listed, self.problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Thing {
        identity: Identity,
        switches: ScriptSwitches,
    }

    impl ScriptObject for Thing {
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

    const ORIGIN: DefinitionOrigin<'static> = DefinitionOrigin {
        source_id: "pz-vanilla",
        file_name: "media/scripts/t.txt",
    };

    fn define(registry: &mut ScriptRegistry<Thing>, module: &str, name: &str, fail: bool) {
        registry.note_module(module);
        registry.define(
            (module, name),
            "body",
            ORIGIN,
            || Thing {
                identity: Identity::new(module, name),
                switches: ScriptSwitches::default(),
            },
            |_| if fail { Err("bad".to_owned()) } else { Ok(()) },
        );
    }

    fn names(registry: ScriptRegistry<Thing>) -> Vec<String> {
        registry
            .finish()
            .0
            .iter()
            .map(|t| t.identity.full_name())
            .collect()
    }

    #[test]
    fn modules_come_in_the_order_met_and_names_in_hash_order() {
        let mut registry = ScriptRegistry::new("thing");
        for (module, name) in [("Mod", "a"), ("Base", "q"), ("Base", "a"), ("Mod", "q")] {
            define(&mut registry, module, name, false);
        }
        // "a" is in bucket 1 and "q" also in bucket 1 of a table of 16; ties keep the order met.
        assert_eq!(names(registry), vec!["Mod.a", "Mod.q", "Base.q", "Base.a"]);
    }

    #[test]
    fn a_failed_definition_removes_the_object_for_good() {
        let mut registry = ScriptRegistry::new("thing");
        define(&mut registry, "Base", "x", false);
        define(&mut registry, "Base", "x", true);
        define(&mut registry, "Base", "x", false);
        let (listed, problems) = registry.finish();
        assert!(listed.is_empty());
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn the_second_step_removes_the_objects_it_rejects() {
        let mut registry = ScriptRegistry::new("thing");
        define(&mut registry, "Base", "keep", false);
        define(&mut registry, "Base", "drop", false);
        registry.settle(|thing| {
            if thing.identity.name == "drop" {
                Err("rejected".to_owned())
            } else {
                Ok(())
            }
        });
        let (listed, problems) = registry.finish();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].identity.name, "keep");
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn repeated_definitions_make_one_object_with_every_body() {
        let mut registry = ScriptRegistry::new("thing");
        define(&mut registry, "Base", "x", false);
        define(&mut registry, "Base", "x", false);
        let (listed, _) = registry.finish();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].identity.loaded_body_count(), 4);
    }
}
