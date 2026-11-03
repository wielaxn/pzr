//! Mannequin scripts (spec small-kinds.md M1 to M4).

use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, nested_entries};

use super::SmallScript;

/// M1: the value words that make `female` true besides `true` in any case.
const TRUE_WORDS: [&str; 2] = ["1", "1.0"];

/// A mannequin: the model, pose and outfit a shop window or a room shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Mannequin {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    pub female: bool,
    pub model: Option<String>,
    pub texture: Option<String>,
    pub anim_set: Option<String>,
    pub anim_state: Option<String>,
    pub pose: Option<String>,
    pub outfit: Option<String>,
}

impl ScriptObject for Mannequin {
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

impl SmallScript for Mannequin {
    const KIND: &'static str = "mannequin";

    fn new(module: &str, name: &str) -> Mannequin {
        Mannequin {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            female: true,
            model: None,
            texture: None,
            anim_set: None,
            anim_state: None,
            pose: None,
            outfit: None,
        }
    }

    /// M1, M2: a repeated definition clears the six text values first and keeps `female`.
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        if self.identity.bodies.len() > 1 {
            self.clear_texts();
        }
        for (key, value) in nested_entries(block) {
            if self.switches.apply(key, value) {
                continue;
            }
            self.apply_entry(&key.to_ascii_lowercase(), value);
        }
        Ok(())
    }
}

impl Mannequin {
    fn clear_texts(&mut self) {
        self.model = None;
        self.texture = None;
        self.anim_set = None;
        self.anim_state = None;
        self.pose = None;
        self.outfit = None;
    }

    /// M1: `key` is lowercase. An empty value is not skipped: it overwrites the earlier value with none.
    fn apply_entry(&mut self, key: &str, value: &str) {
        let text = || (!value.is_empty()).then(|| value.to_owned());
        match key {
            "female" => self.female = female_word(value),
            "model" => self.model = text(),
            "texture" => self.texture = text(),
            "animset" => self.anim_set = text(),
            "animstate" => self.anim_state = text(),
            "pose" => self.pose = text(),
            "outfit" => self.outfit = text(),
            _ => {}
        }
    }
}

/// M1: `true` in any case, `1` or `1.0`; anything else, a blank value included, is false.
fn female_word(value: &str) -> bool {
    value.eq_ignore_ascii_case("true") || TRUE_WORDS.contains(&value)
}
