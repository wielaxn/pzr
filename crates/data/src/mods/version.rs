//! Which folder of a mod holds the files for this game version. spec: data.mods.layout.001 V1.

/// The game version the engine targets, as `major * 1000 + minor` (42.22).
pub const GAME_VERSION: i32 = 42_022;
/// The oldest version folder the game accepts (42.0), and the name used when none qualifies.
const OLDEST_VERSION_FOLDER: i32 = 42_000;
const DEFAULT_VERSION_FOLDER: &str = "42.0";
const MOST_MINOR: i32 = 999;

/// V1: the number a folder name stands for: the first part times 1000 plus the second part (at most 999); a part
/// that is not a whole number counts as 0.
pub fn folder_version(name: &str) -> i32 {
    let mut parts = name.split('.');
    let major = whole_or_zero(parts.next().unwrap_or(""));
    match parts.next() {
        None => major.saturating_mul(1000),
        Some(minor) => major
            .saturating_mul(1000)
            .saturating_add(whole_or_zero(minor).min(MOST_MINOR)),
    }
}

/// An optional sign and digits, else 0.
fn whole_or_zero(text: &str) -> i32 {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return 0;
    }
    text.parse().unwrap_or(0)
}

/// V1: the version folder among the entries of a mod folder: the entry with the largest number from 42.0 up to the
/// game version. Entries with the same number: the one listed last wins (give the entries in listing order).
pub fn choose_version_folder<'a>(entries: impl IntoIterator<Item = &'a str>) -> String {
    let mut best = OLDEST_VERSION_FOLDER;
    let mut chosen = DEFAULT_VERSION_FOLDER;
    for name in entries {
        let number = folder_version(name);
        if (best..=GAME_VERSION).contains(&number) {
            best = number;
            chosen = name;
        }
    }
    chosen.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_names_become_numbers() {
        assert_eq!(folder_version("42"), 42_000);
        assert_eq!(folder_version("42.13"), 42_013);
        assert_eq!(folder_version("42.1.5"), 42_001);
        assert_eq!(folder_version("42.5000"), 42_999);
        assert_eq!(folder_version("common"), 0);
        assert_eq!(folder_version("v42"), 0);
    }

    #[test]
    fn the_highest_folder_not_above_the_game_version_wins() {
        let entries = [
            "41", "42", "42.13", "42.22", "42.23", "43", "common", "v42", "42.1.5",
        ];
        assert_eq!(choose_version_folder(entries), "42.22");
        assert_eq!(choose_version_folder(["common"]), "42.0");
        assert_eq!(choose_version_folder(["42", "42.0"]), "42.0");
    }
}
