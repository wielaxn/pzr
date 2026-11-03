//! The value forms of vehicle scripts (spec vehicles.md G3 to G6) and the block helpers they share.

use crate::items::{read_integer, read_number};
use crate::script::trim_script;

/// G6: the pieces of a vector are cut at single space characters.
const VECTOR_SEPARATOR: char = ' ';

/// G5: a number, as item-scripts I4 reads it. A value that cannot be read is an error that removes the vehicle.
pub fn number(key: &str, value: &str) -> Result<f32, String> {
    read_number(value).ok_or_else(|| format!("{key} = {value} is not a number"))
}

/// G5: an integer, as item-scripts I3 reads it.
pub fn integer(key: &str, value: &str) -> Result<i32, String> {
    read_integer(value).ok_or_else(|| format!("{key} = {value} is not an integer"))
}

/// G6: the first `N` pieces between single spaces, each a number; extra pieces are ignored. Too few pieces, an
/// empty piece (two spaces in a row) or a tab inside a piece is an error.
pub fn vector<const N: usize>(key: &str, value: &str) -> Result<[f32; N], String> {
    let mut numbers = [0.0; N];
    let mut pieces = value.split(VECTOR_SEPARATOR);
    for slot in &mut numbers {
        let piece = pieces
            .next()
            .ok_or_else(|| format!("{key} = {value} has fewer than {N} numbers"))?;
        *slot = read_number(trim_script(piece))
            .ok_or_else(|| format!("{key} = {value} has a piece that is not a number"))?;
    }
    Ok(numbers)
}

/// Text where an empty value means none.
pub fn text_or_none(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_owned())
}

pub use crate::script::{block_id, nested_entries};

/// The element of a list that has the id, or a new one added at the end. An element without an id is never
/// found, so a block without an id adds an element each time.
pub fn find_or_add<'l, T>(
    items: &'l mut Vec<T>,
    id: Option<&str>,
    id_of: impl Fn(&T) -> Option<&str>,
    new: impl FnOnce() -> T,
) -> &'l mut T {
    let found = id.and_then(|id| items.iter().position(|item| id_of(item) == Some(id)));
    let at = found.unwrap_or_else(|| {
        items.push(new());
        items.len() - 1
    });
    &mut items[at]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors_take_the_first_pieces_and_reject_short_or_spaced_input() {
        assert_eq!(vector::<3>("v", "1 2.5 -3"), Ok([1.0, 2.5, -3.0]));
        assert_eq!(vector::<2>("v", "1 2 3 4"), Ok([1.0, 2.0]));
        for bad in ["1 2", "1  2 3", "1\t2\t3", "1 2 x", ""] {
            assert!(vector::<3>("v", bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn numbers_and_integers_follow_the_item_script_forms() {
        assert_eq!(number("mass", "1.5f"), Ok(1.5));
        assert_eq!(number("mass", "0x1p3"), Ok(8.0));
        assert!(number("mass", "abc").is_err());
        assert_eq!(integer("seats", "+4"), Ok(4));
        assert!(integer("seats", "2.5").is_err());
    }
}
