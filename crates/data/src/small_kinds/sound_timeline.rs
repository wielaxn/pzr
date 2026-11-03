//! Sound timeline scripts (spec small-kinds.md N1 to N3).

use crate::items::read_integer;
use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, nested_entries};

use super::SmallScript;

/// N3: what `getPosition` gives for a key that was not given.
pub const NO_POSITION: i32 = -1;

/// The named moments of a looping sound event, in milliseconds.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundTimeline {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    /// N1: key as written (case-sensitive) and position, in the order first given.
    pub positions: Vec<(String, i32)>,
}

impl ScriptObject for SoundTimeline {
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

impl SmallScript for SoundTimeline {
    const KIND: &'static str = "soundTimeline";

    fn new(module: &str, name: &str) -> SoundTimeline {
        SoundTimeline {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            positions: Vec::new(),
        }
    }

    /// N1, N2: a repeated definition clears the positions first. Every entry with a key is a position; the
    /// value is an integer, 0 when it is not one; a repeated key keeps the last value.
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        if self.identity.bodies.len() > 1 {
            self.positions.clear();
        }
        for (key, value) in nested_entries(block) {
            if self.switches.apply(key, value) {
                continue;
            }
            let position = read_integer(value).unwrap_or(0);
            match self.positions.iter_mut().find(|(known, _)| known == key) {
                Some(slot) => slot.1 = position,
                None => self.positions.push((key.to_owned(), position)),
            }
        }
        Ok(())
    }
}

impl SoundTimeline {
    /// N3: `getPosition(key)`.
    pub fn position(&self, key: &str) -> i32 {
        self.positions
            .iter()
            .find(|(known, _)| known == key)
            .map_or(NO_POSITION, |(_, position)| *position)
    }
}
