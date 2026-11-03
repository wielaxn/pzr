//! The blocks inside a part or passenger: animations, the container (spec vehicles.md T3, P3).

use std::collections::BTreeMap;

use crate::items::read_boolean;
use crate::script::Block;

use super::values::{block_id, find_or_add, integer, nested_entries, number, text_or_none, vector};

const DEFAULT_ANIM_RATE: f32 = 1.0;
/// T3: a sound map entry is a sound name and a file, cut at a single space.
const SOUND_MAP_SEPARATOR: char = ' ';
/// V9b: the seat number of a container that names no passenger that exists.
pub const NO_SEAT: i32 = -1;
/// T4: the container sounds a vehicle part answers, by name.
pub const OPEN_SOUND: &str = "ContainerOpen";
pub const CLOSE_SOUND: &str = "ContainerClose";
pub const PUT_SOUND: &str = "ContainerPut";
pub const TAKE_SOUND: &str = "ContainerTake";

/// An animation of a part or a passenger (T3). Lua sees only whether an id exists; the values are kept for
/// copying and for the animation system.
#[derive(Debug, Clone, PartialEq)]
pub struct PartAnim {
    pub id: Option<String>,
    pub angle: [f32; 3],
    pub anim: Option<String>,
    pub animate: bool,
    pub looped: bool,
    pub reverse: bool,
    pub rate: f32,
    pub offset: [f32; 3],
    pub sound: Option<String>,
}

impl PartAnim {
    /// T3: an `anim` block merges into the animation with its id.
    pub fn merge(anims: &mut Vec<PartAnim>, block: &Block<'_>) -> Result<(), String> {
        let id = block_id(block);
        let anim = find_or_add(
            anims,
            id,
            |a| a.id.as_deref(),
            || PartAnim {
                id: id.map(str::to_owned),
                angle: [0.0; 3],
                anim: None,
                animate: true,
                looped: false,
                reverse: false,
                rate: DEFAULT_ANIM_RATE,
                offset: [0.0; 3],
                sound: None,
            },
        );
        for (key, value) in nested_entries(block) {
            match key {
                "angle" => anim.angle = vector(key, value)?,
                "anim" => anim.anim = text_or_none(value),
                "animate" => anim.animate = read_boolean(value),
                "loop" => anim.looped = read_boolean(value),
                "reverse" => anim.reverse = read_boolean(value),
                "rate" => anim.rate = number(key, value)?,
                "offset" => anim.offset = vector(key, value)?,
                "sound" => anim.sound = text_or_none(value),
                _ => {}
            }
        }
        Ok(())
    }
}

/// What a part holds items in (T3).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Container {
    pub capacity: i32,
    pub condition_affects_capacity: bool,
    pub content_type: Option<String>,
    /// The id of the passenger whose seat this is, as written.
    pub seat: Option<String>,
    /// V9b: the index of the passenger named by `seat`, [`NO_SEAT`] when there is none.
    pub seat_index: i32,
    /// Sound file by sound name (`ContainerOpen` and the others).
    pub sounds: BTreeMap<String, String>,
    pub test: Option<String>,
}

impl Container {
    /// A container no block set a value on.
    pub fn new() -> Container {
        Container {
            seat_index: NO_SEAT,
            ..Container::default()
        }
    }

    /// T3: a `container` block updates the part's container, creating it the first time.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in nested_entries(block) {
            match key {
                "capacity" => self.capacity = integer(key, value)?,
                "conditionAffectsCapacity" => self.condition_affects_capacity = read_boolean(value),
                "contentType" => self.content_type = text_or_none(value),
                "seat" => self.seat = text_or_none(value),
                "soundMap" => self.add_sound(value),
                "test" => self.test = text_or_none(value),
                _ => {}
            }
        }
        Ok(())
    }

    /// T3: `<name> <file>` is exactly two words with a non-empty first one, stored by the exact name.
    fn add_sound(&mut self, value: &str) {
        let words: Vec<&str> = value.split(SOUND_MAP_SEPARATOR).collect();
        if let [name, file] = words[..]
            && !name.is_empty()
        {
            self.sounds.insert(name.to_owned(), file.to_owned());
        }
    }

    /// The file of a container sound, by its name.
    pub fn sound(&self, name: &str) -> Option<&str> {
        self.sounds.get(name).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::read_generic_block;

    #[test]
    fn sound_map_takes_exactly_two_words_and_keeps_the_exact_name() {
        let mut container = Container::new();
        let block = read_generic_block(
            "container c { soundMap = ContainerPut A, soundMap = ContainerTake, \
             soundMap = ContainerOpen a b, soundMap = containerclose Z, }",
        )
        .unwrap();
        container.apply_block(&block).unwrap();
        assert_eq!(container.sound(PUT_SOUND), Some("A"));
        assert_eq!(container.sound(TAKE_SOUND), None);
        assert_eq!(container.sound(OPEN_SOUND), None);
        assert_eq!(container.sound(CLOSE_SOUND), None);
        assert_eq!(
            container.sounds.get("containerclose").map(String::as_str),
            Some("Z")
        );
    }

    #[test]
    fn a_bad_capacity_is_an_error() {
        let block = read_generic_block("container c { capacity = lots, }").unwrap();
        assert!(Container::new().apply_block(&block).is_err());
    }
}
