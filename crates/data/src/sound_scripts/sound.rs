//! One `sound` block applied onto a sound (spec sounds.md S1 to S8).

use crate::script::{Block, Entry, Identity, Part, ScriptObject, ScriptSwitches, split_entry};

use super::clip::SoundClip;

/// S3: the category of a sound that names none.
const DEFAULT_CATEGORY: &str = "General";
const CLIP_KIND: &str = "clip";

/// S3: the volume group a sound plays in, written exactly as shown.
const MASTER_NAMES: [&str; 4] = ["Primary", "Ambient", "Music", "VehicleEngine"];
const DEFAULT_MASTER: &str = "Primary";

/// A game sound name and the clips it can play. A sound defined again is replaced completely (S7).
///
/// `is3D`, `maxInstancesPerEmitter` and the reverb settings have no Lua view and are not stored.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundScript {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    pub category: String,
    pub looped: bool,
    /// One of the master names.
    pub master: String,
    pub clips: Vec<SoundClip>,
}

impl ScriptObject for SoundScript {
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

impl SoundScript {
    /// A sound with every default.
    pub fn new(module: &str, name: &str) -> SoundScript {
        SoundScript {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            category: DEFAULT_CATEGORY.to_owned(),
            looped: false,
            master: DEFAULT_MASTER.to_owned(),
            clips: Vec::new(),
        }
    }

    /// S7: the settings and clips are back to their defaults before a definition applies; the definitions
    /// recorded in the identity and the switches stay.
    fn reset_to_defaults(&mut self) {
        let fresh = SoundScript::new(&self.identity.module, &self.identity.name);
        self.category = fresh.category;
        self.looped = fresh.looped;
        self.master = fresh.master;
        self.clips = fresh.clips;
    }

    /// S2 to S4, S7: applies one block. An entry without a value, a bad master, volume, pitch or distance
    /// removes the sound (S6).
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        self.reset_to_defaults();
        for part in &block.parts {
            match part {
                Part::Entry(piece) => self.apply_piece(piece)?,
                Part::Block(child) if child.kind() == CLIP_KIND => {
                    self.clips.push(SoundClip::read(child)?);
                }
                Part::Block(_) => {}
            }
        }
        Ok(())
    }

    fn apply_piece(&mut self, piece: &str) -> Result<(), String> {
        let (key, value) = match split_entry(piece) {
            Entry::NoValue(key) => return Err(format!("{key} has no value")),
            Entry::KeyValue { key, value } => (key, value),
        };
        if self.switches.apply(key, value) {
            return Ok(());
        }
        match key {
            "category" => self.category = value.to_owned(),
            "loop" => self.looped = value.eq_ignore_ascii_case("true"),
            "master" => {
                if !MASTER_NAMES.contains(&value) {
                    return Err(format!("master = {value} is not a master name"));
                }
                self.master = value.to_owned();
            }
            _ => {}
        }
        Ok(())
    }

    /// S5: only a sound with a clip is in the sound table.
    pub fn is_in_sound_table(&self) -> bool {
        !self.clips.is_empty()
    }

    /// V2: `getMaxDistanceOfClips`: the largest `distanceMax` given by a clip; 0 when none gives one.
    pub fn max_distance_of_clips(&self) -> i32 {
        self.clips
            .iter()
            .filter_map(|clip| clip.distance_max)
            .max()
            .unwrap_or(0)
    }
}
