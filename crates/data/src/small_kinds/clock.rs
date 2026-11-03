//! Clock scripts (spec small-kinds.md L1). Source only: no Lua view of the values.

use crate::items::{read_boolean, read_number};
use crate::script::{Block, Identity, ScriptObject, ScriptSwitches, block_id, nested_entries};

use super::SmallScript;

const HAND_KIND: &str = "hand";
const HOUR_HAND_ID: &str = "hour";
const MINUTE_HAND_ID: &str = "minute";
/// L1: the file a hand uses when its block names no texture.
const DEFAULT_TEXTURE_FILE: &str = "white.png";
const TEXTURE_FOLDER: &str = "media/textures/";
const TEXTURE_EXTENSION: &str = ".png";
const DEFAULT_LENGTH: f32 = 1.0;
const DEFAULT_THICKNESS: f32 = 0.1;
const DEFAULT_COLOUR: [f32; 4] = [1.0; 4];
const COLOUR_NUMBERS: usize = 4;
const TEXTURE_INFO_NUMBERS: usize = 4;
const HAND_OFFSET_NUMBERS: usize = 3;

/// One hand of a clock.
#[derive(Debug, Clone, PartialEq)]
pub struct ClockHand {
    pub length: f32,
    pub thickness: f32,
    /// The texture file: `media/textures/<name>.png`, or `white.png` without a name.
    pub texture_file: String,
    /// Width, height, and the axis point as a share of each.
    pub texture_info: [f32; 4],
    pub rgba: [f32; 4],
}

impl Default for ClockHand {
    fn default() -> Self {
        ClockHand {
            length: DEFAULT_LENGTH,
            thickness: DEFAULT_THICKNESS,
            texture_file: DEFAULT_TEXTURE_FILE.to_owned(),
            texture_info: [0.0; 4],
            rgba: DEFAULT_COLOUR,
        }
    }
}

impl ClockHand {
    /// L1: a hand block that is read starts again from the defaults.
    fn read(block: &Block<'_>) -> ClockHand {
        let mut hand = ClockHand::default();
        for (key, value) in nested_entries(block) {
            match key.to_ascii_lowercase().as_str() {
                "length" => hand.length = read_number(value).unwrap_or(0.0),
                "thickness" => hand.thickness = read_number(value).unwrap_or(0.0),
                "texture" => {
                    hand.texture_file = format!("{TEXTURE_FOLDER}{value}{TEXTURE_EXTENSION}");
                }
                "textureinfo" => hand.texture_info = texture_info(value),
                "rgba" => {
                    if let Some(colour) = numbers_at_blanks::<COLOUR_NUMBERS>(value) {
                        hand.rgba = colour;
                    }
                }
                _ => {}
            }
        }
        hand
    }
}

/// L1: width, height, axis x, axis y with the axis divided by the size; a blank value gives NaN.
fn texture_info(value: &str) -> [f32; 4] {
    if value.is_empty() {
        return [f32::NAN; TEXTURE_INFO_NUMBERS];
    }
    let [width, height, axis_x, axis_y] =
        numbers_at_blanks::<TEXTURE_INFO_NUMBERS>(value).unwrap_or([0.0; TEXTURE_INFO_NUMBERS]);
    [width, height, axis_x / width, axis_y / height]
}

/// Numbers cut at runs of blanks; a number that fails to read is 0. `None` unless there are exactly `N` pieces.
fn numbers_at_blanks<const N: usize>(value: &str) -> Option<[f32; N]> {
    let pieces: Vec<&str> = value.split_whitespace().collect();
    if pieces.len() != N {
        return None;
    }
    let mut numbers = [0.0; N];
    for (slot, piece) in numbers.iter_mut().zip(pieces) {
        *slot = read_number(piece).unwrap_or(0.0);
    }
    Some(numbers)
}

/// A clock that draws hands over a sprite or replaces the sprite.
#[derive(Debug, Clone, PartialEq)]
pub struct Clock {
    pub identity: Identity,
    pub switches: ScriptSwitches,
    pub replacement_sprite: Option<String>,
    pub north: bool,
    pub hand_offset: [f32; 3],
    /// No nested blocks and neither `handOffset` nor `north`: the clock only swaps the sprite.
    pub replacement_only: bool,
    pub hour_hand: ClockHand,
    pub minute_hand: ClockHand,
}

impl ScriptObject for Clock {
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

impl SmallScript for Clock {
    const KIND: &'static str = "clock";

    fn new(module: &str, name: &str) -> Clock {
        Clock {
            identity: Identity::new(module, name),
            switches: ScriptSwitches::default(),
            replacement_sprite: None,
            north: false,
            hand_offset: [0.0; HAND_OFFSET_NUMBERS],
            replacement_only: false,
            hour_hand: ClockHand::default(),
            minute_hand: ClockHand::default(),
        }
    }

    /// L1: the sprite, offset, `north` and the replacement-only flag are cleared before each read.
    fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        self.replacement_sprite = None;
        self.north = false;
        self.hand_offset = [0.0; HAND_OFFSET_NUMBERS];
        let mut has_offset_or_north = false;
        for (key, value) in nested_entries(block) {
            if self.switches.apply(key, value) {
                continue;
            }
            match key.to_ascii_lowercase().as_str() {
                "replacementsprite" => self.replacement_sprite = Some(value.to_owned()),
                "north" => {
                    self.north = read_boolean_word(value);
                    has_offset_or_north = true;
                }
                "handoffset" => {
                    self.hand_offset = numbers_at_blanks::<HAND_OFFSET_NUMBERS>(value)
                        .unwrap_or([0.0; HAND_OFFSET_NUMBERS]);
                    has_offset_or_north = true;
                }
                _ => {}
            }
        }
        self.replacement_only = block.children().next().is_none() && !has_offset_or_north;
        if !self.replacement_only {
            self.read_hands(block);
        }
        Ok(())
    }
}

impl Clock {
    /// L1: the `hand` blocks whose id is `hour` or `minute` (any case) are read.
    fn read_hands(&mut self, block: &Block<'_>) {
        for hand_block in block.children().filter(|b| b.kind() == HAND_KIND) {
            match block_id(hand_block).map(str::to_ascii_lowercase).as_deref() {
                Some(HOUR_HAND_ID) => self.hour_hand = ClockHand::read(hand_block),
                Some(MINUTE_HAND_ID) => self.minute_hand = ClockHand::read(hand_block),
                _ => {}
            }
        }
    }
}

/// M1: a boolean word: `true` in any case, `1` or `1.0`.
fn read_boolean_word(value: &str) -> bool {
    read_boolean(value) || value == "1" || value == "1.0"
}
