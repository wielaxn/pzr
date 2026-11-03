//! Trait and profession definitions (spec `spec/data/character-definitions.md`): the lists the character creation
//! screen reads, with their cost, texts, experience boosts, granted traits and recipes, and the traits each
//! trait excludes.
//!
//! [`CharacterReader::read_module`] takes the module blocks of every script file in load order;
//! [`CharacterReader::finish`] gives the [`CharacterCatalog`] (C8). The description a definition shows after the
//! game's own Lua has rewritten it at boot (C10) is not computed here: [`CharacterDefinition::description`] is the
//! text before that.

mod definition;
mod exclusion;
mod registered;

pub use definition::{CharacterDefinition, DefinitionKind, translate};
pub use registered::{REGISTERED_PROFESSIONS, REGISTERED_TRAITS};

use crate::script::{
    Block, DefinitionOrigin, Identity, LoadProblem, ScriptObject, ScriptRegistry, ScriptSwitches,
    name_without_kind_word,
};

/// The definitions in list order (C8).
#[derive(Debug, Clone, Default)]
pub struct CharacterCatalog {
    pub traits: Vec<CharacterDefinition>,
    pub professions: Vec<CharacterDefinition>,
    pub problems: Vec<LoadProblem>,
}

impl CharacterCatalog {
    /// `getCharacterTraitDefinition(type)`.
    pub fn trait_of_type(&self, type_id: &str) -> Option<&CharacterDefinition> {
        self.traits.iter().find(|d| d.type_id == type_id)
    }
}

/// A block as the registry holds it: its place in the hash order is kept even when no definition came of it.
struct BlockDefinition {
    identity: Identity,
    definition: Option<CharacterDefinition>,
}

impl ScriptObject for BlockDefinition {
    fn identity(&self) -> &Identity {
        &self.identity
    }
    fn identity_mut(&mut self) -> &mut Identity {
        &mut self.identity
    }
    fn switches(&self) -> ScriptSwitches {
        ScriptSwitches::default()
    }
}

/// Collects trait and profession blocks in load order.
pub struct CharacterReader {
    traits: ScriptRegistry<BlockDefinition>,
    professions: ScriptRegistry<BlockDefinition>,
    problems: Vec<LoadProblem>,
}

impl Default for CharacterReader {
    fn default() -> Self {
        CharacterReader {
            traits: ScriptRegistry::new(DefinitionKind::Trait.block_kind()),
            professions: ScriptRegistry::new(DefinitionKind::Profession.block_kind()),
            problems: Vec::new(),
        }
    }
}

impl CharacterReader {
    /// Reads the definition blocks of one module block.
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let module_name = module.name();
        self.traits.note_module(module_name);
        self.professions.note_module(module_name);
        for block in module.children() {
            let kind = match block.kind() {
                "character_trait_definition" => DefinitionKind::Trait,
                "character_profession_definition" => DefinitionKind::Profession,
                _ => continue,
            };
            let name = name_without_kind_word(block.header, kind.block_kind());
            let result = CharacterDefinition::read(kind, block);
            if let Err(reason) = &result {
                self.problems.push(LoadProblem::ScriptRemoved {
                    kind: kind.block_kind(),
                    full_name: format!("{module_name}.{name}"),
                    file_name: origin.file_name.to_owned(),
                    reason: reason.clone(),
                });
            }
            let registry = match kind {
                DefinitionKind::Trait => &mut self.traits,
                DefinitionKind::Profession => &mut self.professions,
            };
            registry.define(
                (module_name, &name),
                block.text,
                origin,
                || BlockDefinition {
                    identity: Identity::new(module_name, &name),
                    definition: None,
                },
                |slot| {
                    slot.definition = result.ok();
                    Ok(())
                },
            );
        }
    }

    /// C8: the definitions in the order of their block names' hash order; a type defined twice keeps its first
    /// position and the later definition replaces the earlier. Traits then get the exclusions their granted
    /// traits bring (C7).
    pub fn finish(self) -> CharacterCatalog {
        let (trait_blocks, trait_problems) = self.traits.finish();
        let (profession_blocks, profession_problems) = self.professions.finish();
        let mut problems = self.problems;
        problems.extend(trait_problems);
        problems.extend(profession_problems);
        let mut traits = list_of_types(trait_blocks);
        exclusion::close_exclusions(&mut traits);
        CharacterCatalog {
            traits,
            professions: list_of_types(profession_blocks),
            problems,
        }
    }
}

fn list_of_types(blocks: Vec<BlockDefinition>) -> Vec<CharacterDefinition> {
    let mut list: Vec<CharacterDefinition> = Vec::new();
    for definition in blocks.into_iter().filter_map(|b| b.definition) {
        match list.iter().position(|d| d.type_id == definition.type_id) {
            Some(at) => list[at] = definition,
            None => list.push(definition),
        }
    }
    list
}

#[cfg(test)]
mod tests;
