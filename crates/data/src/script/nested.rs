//! Reading the entries and ids of the blocks nested inside a script block (spec vehicles.md G1, G4; small-kinds.md
//! K1).

use super::blocks::Block;
use super::text::trim_script;

/// G4: the entries of a nested block, cut at the first `=`, key and value trimmed. An entry without `=` has the
/// whole text as its key and the empty text as its value; an entry with an empty key is left out.
pub fn nested_entries<'t, 'b>(
    block: &'b Block<'t>,
) -> impl Iterator<Item = (&'t str, &'t str)> + 'b {
    block
        .entries()
        .map(|entry| match entry.split_once('=') {
            Some((key, value)) => (trim_script(key), trim_script(value)),
            None => (trim_script(entry), ""),
        })
        .filter(|(key, _)| !key.is_empty())
}

/// G1: the id of a block: the second word of its header, none for a header of one word.
pub fn block_id<'t>(block: &Block<'t>) -> Option<&'t str> {
    block
        .name()
        .split([' ', '\t'])
        .next()
        .filter(|id| !id.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::read_generic_block;

    #[test]
    fn entries_without_equals_have_an_empty_value_and_empty_keys_are_left_out() {
        let block = read_generic_block("x A { a = b = c, junk, = 5, k =, }").unwrap();
        let entries: Vec<_> = nested_entries(&block).collect();
        assert_eq!(entries, vec![("a", "b = c"), ("junk", ""), ("k", "")]);
    }

    #[test]
    fn ids_come_from_the_second_header_word() {
        let block = read_generic_block("part Door Front { a = 1, }").unwrap();
        assert_eq!(block_id(&block), Some("Door"));
        let block = read_generic_block("model { a = 1, }").unwrap();
        assert_eq!(block_id(&block), None);
    }
}
