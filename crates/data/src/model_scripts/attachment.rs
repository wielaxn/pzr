//! The `attachment` child blocks of a model (spec models.md M4, M5, M10).

use crate::items::read_number;
use crate::script::{Block, split_at_first_equals};

/// M4: the scale of an attachment that gives none or a bad one.
const DEFAULT_ATTACHMENT_SCALE: f32 = 1.0;
/// M5: offsets and rotations are cut at single space characters.
const NUMBER_SEPARATOR: char = ' ';
/// M5: how many numbers an offset or rotation needs.
const NUMBER_COUNT: usize = 3;

/// Where a model attaches to a bone, merged from its definitions by id (M4).
#[derive(Debug, Clone, PartialEq)]
pub struct Attachment {
    pub id: String,
    pub bone: Option<String>,
    pub offset: [f32; 3],
    pub rotate: [f32; 3],
    pub scale: f32,
}

impl Attachment {
    /// M4: an attachment that sets nothing.
    pub fn new(id: &str) -> Attachment {
        Attachment {
            id: id.to_owned(),
            bone: None,
            offset: [0.0; 3],
            rotate: [0.0; 3],
            scale: DEFAULT_ATTACHMENT_SCALE,
        }
    }

    /// M4, M5: applies the entries of one block; the keys are exact lowercase. A bad offset or rotation fails.
    pub fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String> {
        for (key, value) in block.entries().filter_map(split_at_first_equals) {
            match key {
                "bone" => self.bone = Some(value.to_owned()),
                "offset" => self.offset = three_numbers(key, value)?,
                "rotate" => self.rotate = three_numbers(key, value)?,
                "scale" => self.scale = read_number(value).unwrap_or(DEFAULT_ATTACHMENT_SCALE),
                _ => {}
            }
        }
        Ok(())
    }
}

/// M5: the first three pieces between single spaces, each a number; further pieces are ignored.
fn three_numbers(key: &str, value: &str) -> Result<[f32; 3], String> {
    let numbers: Vec<f32> = value
        .split(NUMBER_SEPARATOR)
        .take(NUMBER_COUNT)
        .map(read_number)
        .collect::<Option<_>>()
        .ok_or_else(|| format!("{key} = {value} has a piece that is not a number"))?;
    <[f32; 3]>::try_from(numbers)
        .map_err(|_| format!("{key} = {value} has fewer than three numbers"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_numbers_are_read_and_extra_pieces_ignored() {
        assert_eq!(three_numbers("offset", "1 2.5 -3"), Ok([1.0, 2.5, -3.0]));
        assert_eq!(three_numbers("offset", "1 2 3 junk"), Ok([1.0, 2.0, 3.0]));
    }

    #[test]
    fn fewer_than_three_pieces_or_a_bad_piece_is_an_error() {
        for bad in ["1 2", "1  2 3", "1\t2\t3", "1 2 x", "1 2 3=4", ""] {
            assert!(three_numbers("offset", bad).is_err(), "{bad:?}");
        }
    }
}
