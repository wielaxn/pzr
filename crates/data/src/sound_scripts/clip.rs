//! The `clip` child blocks of a sound (spec sounds.md S2, S4).

use crate::items::{read_integer, read_number};
use crate::script::{Block, Entry, split_entry};

/// S4: the volume and pitch of a clip that gives none.
const DEFAULT_VOLUME: f32 = 1.0;
const DEFAULT_PITCH: f32 = 1.0;
/// S4: what `getMinDistance` and `getMaxDistance` answer when the key was not given.
pub const DEFAULT_DISTANCE: i32 = 10;

/// One thing a sound can play.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundClip {
    /// The name of an audio event.
    pub event: Option<String>,
    /// A sound file.
    pub file: Option<String>,
    pub volume: f32,
    pub pitch: f32,
    pub distance_min: Option<i32>,
    pub distance_max: Option<i32>,
    /// S4: true when the key is present, whatever its value.
    pub stop_immediate: bool,
}

impl SoundClip {
    /// S4: a clip with every default.
    pub fn new() -> SoundClip {
        SoundClip {
            event: None,
            file: None,
            volume: DEFAULT_VOLUME,
            pitch: DEFAULT_PITCH,
            distance_min: None,
            distance_max: None,
            stop_immediate: false,
        }
    }

    /// `getMinDistance`: the given distance, else 10.
    pub fn min_distance(&self) -> i32 {
        self.distance_min.unwrap_or(DEFAULT_DISTANCE)
    }

    /// `getMaxDistance`: the given distance, else 10.
    pub fn max_distance(&self) -> i32 {
        self.distance_max.unwrap_or(DEFAULT_DISTANCE)
    }

    /// S2, S4: reads the clip's entries; the keys are case-sensitive. An entry without a value, a volume or
    /// pitch that is not a number, or a distance that is not an integer fails (the sound is removed).
    pub fn read(block: &Block<'_>) -> Result<SoundClip, String> {
        let mut clip = SoundClip::new();
        for piece in block.entries() {
            match split_entry(piece) {
                Entry::NoValue(key) => return Err(format!("clip entry {key} has no value")),
                Entry::KeyValue { key, value } => clip.apply_entry(key, value)?,
            }
        }
        Ok(clip)
    }

    fn apply_entry(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "event" => self.event = Some(value.to_owned()),
            "file" => self.file = Some(value.to_owned()),
            "volume" => self.volume = number(key, value)?,
            "pitch" => self.pitch = number(key, value)?,
            "distanceMin" => self.distance_min = Some(whole_number(key, value)?),
            "distanceMax" => self.distance_max = Some(whole_number(key, value)?),
            "stopImmediate" => self.stop_immediate = true,
            _ => {}
        }
        Ok(())
    }
}

impl Default for SoundClip {
    fn default() -> Self {
        SoundClip::new()
    }
}

fn number(key: &str, value: &str) -> Result<f32, String> {
    read_number(value).ok_or_else(|| format!("{key} = {value} is not a number"))
}

fn whole_number(key: &str, value: &str) -> Result<i32, String> {
    read_integer(value).ok_or_else(|| format!("{key} = {value} is not an integer"))
}
