//! Merging a mod's entries into the list the game built: an entry that matches an existing one replaces it in
//! place, the others are appended. spec: data.clothing.outfits.001 L3.

/// L3: for each incoming entry, in order, replaces the first existing entry that `same_key` matches, else appends
/// it. Because the search sees entries added a moment ago, two incoming entries with one key collapse into the
/// later one. Entries of the game's own file are added with [`append_all`] instead and never merged.
pub fn merge_into<T>(list: &mut Vec<T>, incoming: Vec<T>, same_key: impl Fn(&T, &T) -> bool) {
    for entry in incoming {
        match list.iter().position(|existing| same_key(existing, &entry)) {
            Some(position) => list[position] = entry,
            None => list.push(entry),
        }
    }
}

/// The game's own entries, kept as they are (also when two share a key).
pub fn append_all<T>(list: &mut Vec<T>, incoming: Vec<T>) {
    list.extend(incoming);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_match_is_replaced_in_place_and_the_rest_appended() {
        let mut list = vec!["a1", "b1", "c1"];
        merge_into(&mut list, vec!["b2", "d2"], |x, y| x[..1] == y[..1]);
        assert_eq!(list, ["a1", "b2", "c1", "d2"]);
    }

    #[test]
    fn two_incoming_entries_with_one_key_collapse_into_the_later() {
        let mut list = vec!["a1"];
        merge_into(&mut list, vec!["x1", "x2"], |x, y| x[..1] == y[..1]);
        assert_eq!(list, ["a1", "x2"]);
    }

    #[test]
    fn the_games_own_duplicates_stay() {
        let mut list: Vec<&str> = Vec::new();
        append_all(&mut list, vec!["a", "a"]);
        assert_eq!(list, ["a", "a"]);
    }
}
