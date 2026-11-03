//! One `timedAction` block applied onto an action (spec timed-actions.md T1 to T7).

use crate::items::{read_boolean, read_integer, read_number};
use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, split_at_first_equals};

/// T3: every exertion name a `metabolics` entry may use, exact case. The oracle lists them (the enumeration Lua
/// reads).
pub const METABOLICS_NAMES: [&str; 24] = [
    "Sleeping",
    "SeatedResting",
    "StandingAtRest",
    "SedentaryActivity",
    "Default",
    "DrivingCar",
    "LightDomestic",
    "HeavyDomestic",
    "DefaultExercise",
    "UsingTools",
    "LightWork",
    "MediumWork",
    "DiggingSpade",
    "HeavyWork",
    "ForestryAxe",
    "Walking2kmh",
    "Walking5kmh",
    "Running10kmh",
    "Running15kmh",
    "JumpFence",
    "ClimbRope",
    "Fitness",
    "FitnessHeavy",
    "MAX",
];

/// T3, T5: the exertion of an action that names none.
const DEFAULT_METABOLICS: &str = "Default";
/// T3, T5: no duration set.
const NO_TIME: i32 = -1;
const PART_SEPARATOR: char = ';';

/// T3: when the action's sound is played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundTime {
    ActionStart,
    AnimationEvent,
    AnimationStart,
}

impl SoundTime {
    /// The lowercase text scripts write and Lua shows.
    pub fn text(self) -> &'static str {
        match self {
            SoundTime::ActionStart => "action_start",
            SoundTime::AnimationEvent => "animation_event",
            SoundTime::AnimationStart => "animation_start",
        }
    }

    fn from_text(text: &str) -> Option<SoundTime> {
        [
            SoundTime::ActionStart,
            SoundTime::AnimationEvent,
            SoundTime::AnimationStart,
        ]
        .into_iter()
        .find(|when| when.text() == text)
    }
}

/// The animation, sound and effort settings of a crafting action, merged from its definitions (T6).
#[derive(Debug, Clone, PartialEq)]
pub struct TimedAction {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    /// One of [`METABOLICS_NAMES`].
    pub metabolics: String,
    pub time: i32,
    pub face_object: bool,
    pub cant_sit: bool,
    pub prop1: Option<String>,
    pub prop2: Option<String>,
    pub action_anim: Option<String>,
    pub anim_var_key: Option<String>,
    pub anim_var_val: Option<String>,
    pub sound: Option<String>,
    pub sound_time: SoundTime,
    pub completion_sound: Option<String>,
    pub muscle_strain_factor: f32,
    /// The body part names as written, trimmed; an unknown name still counts as a part (T3).
    pub muscle_strain_parts: Vec<String>,
}

impl ScriptObject for TimedAction {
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

impl TimedAction {
    /// T5: an action that sets nothing.
    pub fn new(module: &str, name: &str) -> TimedAction {
        TimedAction {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            metabolics: DEFAULT_METABOLICS.to_owned(),
            time: NO_TIME,
            face_object: false,
            cant_sit: false,
            prop1: None,
            prop2: None,
            action_anim: None,
            anim_var_key: None,
            anim_var_val: None,
            sound: None,
            sound_time: SoundTime::ActionStart,
            completion_sound: None,
            muscle_strain_factor: 0.0,
            muscle_strain_parts: Vec::new(),
        }
    }

    /// T2, T6: applies the entries of one block; a bad value removes the action (T7).
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in block.entries().filter_map(split_at_first_equals) {
            if self.switches.apply(key, value) {
                continue;
            }
            self.apply_entry(&key.to_ascii_lowercase(), value)?;
        }
        Ok(())
    }

    /// T2, T3: `key` is lowercase; unknown keys are ignored.
    fn apply_entry(&mut self, key: &str, value: &str) -> Result<(), String> {
        let text = || Some(value.to_owned());
        match key {
            "metabolics" => self.metabolics = metabolics_of(value)?,
            "time" => {
                self.time = read_integer(value)
                    .ok_or_else(|| format!("time = {value} is not an integer"))?;
            }
            "faceobject" => self.face_object = read_boolean(value),
            "cantsit" => self.cant_sit = read_boolean(value),
            "prop1" => self.prop1 = text(),
            "prop2" => self.prop2 = text(),
            "actionanim" => self.action_anim = text(),
            "animvarkey" => self.anim_var_key = text(),
            "animvarval" => self.anim_var_val = text(),
            "sound" => self.sound = text(),
            "soundtime" => {
                self.sound_time = SoundTime::from_text(value)
                    .ok_or_else(|| format!("soundTime = {value} is not a sound time"))?;
            }
            "completionsound" => self.completion_sound = text(),
            "musclestrainfactor" => {
                self.muscle_strain_factor = read_number(value)
                    .ok_or_else(|| format!("muscleStrainFactor = {value} is not a number"))?;
            }
            "musclestrainparts" => self.muscle_strain_parts = body_part_names(value),
            _ => {}
        }
        Ok(())
    }

    /// T4: the action stiffens muscles when it names body parts and a factor above 0.
    pub fn has_muscle_strain(&self) -> bool {
        !self.muscle_strain_parts.is_empty() && self.muscle_strain_factor > 0.0
    }

    /// `getFullType`: `<module>.<name>`.
    pub fn full_type(&self) -> String {
        self.identity.full_name()
    }
}

fn metabolics_of(value: &str) -> Result<String, String> {
    METABOLICS_NAMES
        .contains(&value)
        .then(|| value.to_owned())
        .ok_or_else(|| format!("metabolics = {value} is not an exertion name"))
}

/// T3: the names between semicolons, trimmed; blank pieces are not parts.
fn body_part_names(value: &str) -> Vec<String> {
    value
        .split(PART_SEPARATOR)
        .map(crate::script::trim_script)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}
