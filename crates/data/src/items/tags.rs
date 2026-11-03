//! The registered item tags of this build and their hash values (spec craft-recipes.md T2, T3; item-scripts.md
//! I7), read from `spec/data/item-tag-hashes.tsv`.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::recipes::table_rows;

const TAG_TABLE: &str = include_str!("../../../../spec/data/item-tag-hashes.tsv");

/// One registered tag: its stored name, hash value and registration position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredTag {
    pub name: String,
    pub hash: u32,
    pub position: usize,
}

/// Every registered tag, in registration order.
pub fn registered_tags() -> &'static [RegisteredTag] {
    static TAGS: OnceLock<Vec<RegisteredTag>> = OnceLock::new();
    TAGS.get_or_init(|| {
        let mut tags: Vec<RegisteredTag> = table_rows(TAG_TABLE)
            .filter_map(|cols| tag_row(&cols))
            .collect();
        tags.sort_by_key(|t| t.position);
        tags
    })
}

fn tag_row(cols: &[&str]) -> Option<RegisteredTag> {
    let [name, hash, position, ..] = cols else {
        return None;
    };
    Some(RegisteredTag {
        name: (*name).to_owned(),
        hash: hash.parse::<i32>().ok()? as u32,
        position: position.parse().ok()?,
    })
}

/// The hash value of a registered tag; `None` when the name is not a registered tag.
pub fn registered_tag_hash(tag: &str) -> Option<u32> {
    static BY_NAME: OnceLock<HashMap<&'static str, u32>> = OnceLock::new();
    BY_NAME
        .get_or_init(|| {
            registered_tags()
                .iter()
                .map(|t| (t.name.as_str(), t.hash))
                .collect()
        })
        .get(tag)
        .copied()
}

/// Whether a stored tag name is a registered tag (I7).
pub fn is_registered_tag(tag: &str) -> bool {
    registered_tag_hash(tag).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T3: Marsaglia's 128-bit xorshift with shifts 11, 8 and 19.
    fn next_output(state: &mut [u32; 4]) -> u32 {
        let t = state[0] ^ (state[0] << 11);
        let next = (state[3] ^ (state[3] >> 19)) ^ (t ^ (t >> 8));
        *state = [state[1], state[2], state[3], next];
        next
    }

    #[test]
    fn hashes_are_the_outputs_of_one_xorshift_generator_in_registration_order() {
        let tags = registered_tags();
        assert_eq!(tags.len(), 464);
        let top = 1u32 << 31;
        let mut state = [
            tags[0].hash | top,
            tags[1].hash | top,
            tags[2].hash | top,
            tags[3].hash,
        ];
        for tag in &tags[4..] {
            assert_eq!(next_output(&mut state) & !top, tag.hash, "{}", tag.name);
        }
    }

    #[test]
    fn unregistered_names_are_not_tags() {
        assert!(!is_registered_tag("base:no-such-tag"));
        assert!(is_registered_tag(&tags_first_name()));
    }

    fn tags_first_name() -> String {
        registered_tags()[0].name.clone()
    }
}
