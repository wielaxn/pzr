//! The `*` in a part or passenger id (spec vehicles.md T2).

/// Whether the whole text matches the pattern, `*` standing for any run of characters (also none) and every other
/// character for itself.
pub fn wildcard_matches(pattern: &str, text: &str) -> bool {
    let pieces: Vec<&str> = pattern.split('*').collect();
    let (first, rest) = pieces.split_first().unwrap_or((&"", &[]));
    let Some(mut remaining) = text.strip_prefix(first) else {
        return false;
    };
    let Some((last, middle)) = rest.split_last() else {
        return remaining.is_empty();
    };
    for piece in middle {
        let Some(at) = remaining.find(piece) else {
            return false;
        };
        remaining = &remaining[at + piece.len()..];
    }
    remaining.ends_with(last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_star_stands_for_any_run_of_characters() {
        assert!(wildcard_matches("Door*", "DoorFrontLeft"));
        assert!(wildcard_matches("*Part*", "ZzPartA"));
        assert!(wildcard_matches("*", "Anything"));
        assert!(wildcard_matches("*", ""));
        assert!(wildcard_matches("A*C*E", "ABCDE"));
    }

    #[test]
    fn the_whole_id_must_match() {
        assert!(!wildcard_matches("Door*", "FrontDoor"));
        assert!(!wildcard_matches("Nothing*", "Something"));
        assert!(!wildcard_matches("A*C", "AB"));
        assert!(!wildcard_matches("Door", "DoorFront"));
        assert!(wildcard_matches("Door", "Door"));
        assert!(!wildcard_matches("ab*ab", "ab"));
    }
}
