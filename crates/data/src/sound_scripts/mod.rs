//! Sound scripts (spec `spec/data/sounds.md`): `sound` blocks mapping game sound names to clips, listed in hash
//! order, and the sound table built from them.
//!
//! [`SoundReader::read_module`] takes the module blocks of every script file in load order;
//! [`SoundReader::finish`] gives the [`SoundCatalog`] (S9, S10).

mod clip;
mod sound;

pub use clip::{DEFAULT_DISTANCE, SoundClip};
pub use sound::SoundScript;

use crate::script::{Block, DefinitionOrigin, LoadProblem, ScriptRegistry, name_without_kind_word};

const SOUND_KIND: &str = "sound";

/// The loaded sound scripts in list order, and the sound table made from them.
#[derive(Debug, Clone, Default)]
pub struct SoundCatalog {
    /// S9: every loaded sound script, those without a clip too.
    pub sounds: Vec<SoundScript>,
    /// S10: positions in `sounds` of the sounds in the table, in table order.
    table: Vec<usize>,
    pub problems: Vec<LoadProblem>,
}

impl SoundCatalog {
    fn new(sounds: Vec<SoundScript>, problems: Vec<LoadProblem>) -> SoundCatalog {
        let table = sound_table(&sounds);
        SoundCatalog {
            sounds,
            table,
            problems,
        }
    }

    /// The sounds of the table, in table order (S10).
    pub fn table(&self) -> impl Iterator<Item = &SoundScript> + '_ {
        self.table.iter().map(|&i| &self.sounds[i])
    }

    /// `GameSounds.isKnownSound`: the name (without module) is in the table.
    pub fn is_known(&self, name: &str) -> bool {
        self.table().any(|s| s.identity.name == name)
    }

    /// S10: the distinct categories of the table, sorted by text.
    pub fn categories(&self) -> Vec<&str> {
        let mut categories: Vec<&str> = self.table().map(|s| s.category.as_str()).collect();
        categories.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
        categories.dedup();
        categories
    }

    /// S10: the names of the table's sounds in a category, in table order.
    pub fn sounds_in_category(&self, category: &str) -> Vec<&str> {
        self.table()
            .filter(|s| s.category == category)
            .map(|s| s.identity.name.as_str())
            .collect()
    }
}

/// S10: the list in order, skipping sounds without a clip; a sound of a name already in the table replaces
/// that entry in its place.
fn sound_table(sounds: &[SoundScript]) -> Vec<usize> {
    let mut table: Vec<usize> = Vec::new();
    for (index, sound) in sounds
        .iter()
        .enumerate()
        .filter(|(_, s)| s.is_in_sound_table())
    {
        let same_name = table
            .iter()
            .position(|&i| sounds[i].identity.name == sound.identity.name);
        match same_name {
            Some(place) => table[place] = index,
            None => table.push(index),
        }
    }
    table
}

/// Collects sound definitions in load order.
pub struct SoundReader {
    registry: ScriptRegistry<SoundScript>,
}

impl Default for SoundReader {
    fn default() -> Self {
        SoundReader {
            registry: ScriptRegistry::new(SOUND_KIND),
        }
    }
}

impl SoundReader {
    /// Reads the `sound` blocks of one module block.
    pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
        let module_name = module.name();
        self.registry.note_module(module_name);
        for block in module.children().filter(|b| b.kind() == SOUND_KIND) {
            let name = name_without_kind_word(block.header, SOUND_KIND);
            self.registry.define(
                (module_name, &name),
                block.text,
                origin,
                || SoundScript::new(module_name, &name),
                |sound| sound.apply_block(block),
            );
        }
    }

    /// The sounds that loaded, in list order, with the sound table.
    pub fn finish(self) -> SoundCatalog {
        let (sounds, problems) = self.registry.finish();
        SoundCatalog::new(sounds, problems)
    }
}

#[cfg(test)]
mod tests;
