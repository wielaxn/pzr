//! The profanity word check used for server names and account names: forbidden words with their disguises.
//! spec: data.misc.formats.001 PF1 to PF7 (`spec/data/misc-formats.md`).
//!
//! The lists come from the three `profanity/locales/*_EN.txt` files (given as text; a mod's replacement file is read
//! through the file overlay by the caller).

use std::collections::HashSet;

/// Normalised black words and typed words keep only this many vowels (PF3 step 4).
const MOST_VOWELS: usize = 3;
/// A black word is kept only when its key is longer than this (PF2).
const SHORTEST_KEY_EXCLUSIVE: usize = 2;
/// The whole-word rule that exists in every locale (PF4).
const BUILT_IN_WORD: &str = "ass";
/// Most repeats of the spaced-letters pattern (PF5).
const MOST_SPACED_LETTERS: usize = 20;
const FEWEST_SPACED_LETTERS: usize = 2;
/// Lines of the contains list starting with this are comments (PF2).
const COMMENT_START: &str = "//";
/// The text of the server name message (PF6, English).
const BAD_NAME_MESSAGE: (&str, &str) = (
    "The word, letters or phrase ",
    " cannot be used during server creation. Please try again.",
);

/// The three word lists of a locale, ready to check text.
#[derive(Debug, Clone, Default)]
pub struct ProfanityFilter {
    white: Vec<String>,
    black_keys: HashSet<String>,
    contains: Vec<String>,
}

impl ProfanityFilter {
    /// PF2: builds the filter from the text of the black, contains and white list files.
    pub fn from_lists(black: &str, contains: &str, white: &str) -> ProfanityFilter {
        let mut filter = ProfanityFilter::default();
        for line in file_lines(white) {
            let word = line.to_uppercase().trim().to_owned();
            if !filter.white.contains(&word) {
                filter.white.push(word);
            }
        }
        for line in file_lines(black) {
            let key = filter.key_of(line);
            if key.chars().count() > SHORTEST_KEY_EXCLUSIVE {
                filter.black_keys.insert(key);
            }
        }
        for line in file_lines(contains) {
            if line.starts_with(COMMENT_START) || line.is_empty() {
                continue;
            }
            let entry = line.to_uppercase();
            if !filter.contains.contains(&entry) {
                filter.contains.push(entry);
            }
        }
        filter
    }

    /// PF3: the key of a word.
    fn key_of(&self, word: &str) -> String {
        let upper = word.to_uppercase().trim().to_owned();
        if self.white.contains(&upper) {
            return upper;
        }
        sound_rules(&limit_vowels(&collapse_repeats(&disguises_to_letters(
            &upper,
        ))))
    }

    /// PF4: the text a flagged word is reported as, or nothing when the word is fine. `with_contains` is false for
    /// spaced letters.
    fn flagged_word(&self, word: &str, with_contains: bool) -> Option<String> {
        if self.white.contains(&word.to_uppercase().trim().to_owned()) {
            return None;
        }
        if self.black_keys.contains(&self.key_of(word)) || word.eq_ignore_ascii_case(BUILT_IN_WORD)
        {
            return Some(word.to_owned());
        }
        if !with_contains {
            return None;
        }
        let lower = word.to_lowercase();
        self.contains
            .iter()
            .map(|entry| entry.to_lowercase())
            .find(|entry| lower.contains(entry.as_str()))
    }

    /// PF5, PF6: the flagged words of a text, joined by `, `; empty when nothing is flagged.
    pub fn flagged_text(&self, text: &str) -> String {
        let chars: Vec<char> = text.chars().collect();
        let mut flagged = Vec::new();
        let mut at = 0;
        while at < chars.len() {
            if let Some(end) = spaced_letters_end(&chars, at) {
                let letters: String = chars[at..end]
                    .iter()
                    .filter(|c| !c.is_ascii_whitespace())
                    .collect();
                flagged.extend(self.flagged_word(&letters, false));
                at = end;
            } else if is_word_start(chars[at]) {
                let end = chars[at..]
                    .iter()
                    .position(|&c| !is_word_start(c))
                    .map_or(chars.len(), |p| at + p);
                let word: String = chars[at..end].iter().collect();
                flagged.extend(self.flagged_word(&word, true));
                at = end;
            } else {
                at += 1;
            }
        }
        flagged.join(", ")
    }

    /// `profanityFilterCheck`: whether anything is flagged.
    pub fn is_flagged(&self, text: &str) -> bool {
        !self.flagged_text(text).is_empty()
    }

    /// `checkServerName`: nothing when the name is fine, else the English message.
    pub fn server_name_message(&self, name: &str) -> Option<String> {
        let flagged = self.flagged_text(name);
        (!flagged.is_empty())
            .then(|| format!("{}{flagged}{}", BAD_NAME_MESSAGE.0, BAD_NAME_MESSAGE.1))
    }
}

/// The lines of a list file: split at LF, CRLF or CR; a final empty piece after the last line end is not a line.
fn file_lines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    lines
}

fn is_ascii_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// A character that starts or continues a word token (PF5).
fn is_word_start(c: char) -> bool {
    is_ascii_word(c) || matches!(c, '\'' | '$' | '@' | '-')
}

/// PF5: the end of a spaced-letters match starting at `at`: two to twenty repeats of separator, letter, and a separator
/// after it that is not consumed by the repeat before the last.
fn spaced_letters_end(chars: &[char], at: usize) -> Option<usize> {
    let mut repeats = 0;
    let mut position = at;
    while repeats < MOST_SPACED_LETTERS {
        let separator = chars.get(position).is_some_and(|&c| !is_ascii_word(c));
        let letter = chars
            .get(position + 1)
            .is_some_and(|&c| is_ascii_word(c) || c == '$' || c == '@');
        let followed = chars.get(position + 2).is_some_and(|&c| !is_ascii_word(c));
        if !(separator && letter && followed) {
            break;
        }
        repeats += 1;
        position += 2;
    }
    (repeats >= FEWEST_SPACED_LETTERS).then_some(position)
}

/// PF3 step 2: a run of one look-alike character becomes one letter; runs of characters that are no letter, white
/// space or look-alike vanish.
fn disguises_to_letters(upper: &str) -> String {
    let chars: Vec<char> = upper.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        if let Some(letter) = look_alike_letter(c) {
            out.push(letter);
            while at < chars.len() && chars[at] == c {
                at += 1;
            }
        } else if c.is_ascii_uppercase() || c.is_whitespace() {
            out.push(c);
            at += 1;
        } else {
            at += 1;
        }
    }
    out
}

fn look_alike_letter(c: char) -> Option<char> {
    match c {
        '$' => Some('S'),
        '4' | '@' => Some('A'),
        '3' => Some('E'),
        '7' => Some('T'),
        '0' => Some('O'),
        '1' => Some('I'),
        _ => None,
    }
}

/// PF3 step 3: a run of the same letter A to Z becomes one.
fn collapse_repeats(text: &str) -> String {
    let mut out = String::new();
    let mut last: Option<char> = None;
    for c in text.chars() {
        if c.is_ascii_uppercase() && last == Some(c) {
            continue;
        }
        out.push(c);
        last = Some(c);
    }
    out
}

/// PF3 step 4: only the first three vowels stay.
fn limit_vowels(text: &str) -> String {
    let mut seen = 0;
    text.chars()
        .filter(|c| {
            if !"AEIOU".contains(*c) {
                return true;
            }
            seen += 1;
            seen <= MOST_VOWELS
        })
        .collect()
}

/// PF3 step 5: the sound rules, one pass from left to right; each place is rewritten at most once.
fn sound_rules(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        let next = chars.get(at + 1).copied();
        let previous = at.checked_sub(1).map(|i| chars[i]);
        match (c, next) {
            ('K' | 'G' | 'P', Some('N')) | ('A', Some('E')) | ('W', Some('R')) if at == 0 => {
                out.push(next.unwrap_or(c));
                at += 2;
            }
            ('B', _) if at == chars.len() - 1 && previous == Some('M') => at += 1,
            ('Z', _) => {
                out.push('S');
                at += 1;
            }
            ('C', Some('K')) => {
                out.push('K');
                at += 2;
            }
            ('Q', _) => {
                out.push('K');
                at += 1;
            }
            ('V', _) => {
                out.push('F');
                at += 1;
            }
            ('X', _) if at == 0 => {
                out.push('S');
                at += 1;
            }
            ('X', _) if previous.is_some_and(is_ascii_word) => {
                out.push_str("KS");
                at += 1;
            }
            ('P', Some('H')) => {
                out.push('F');
                at += 2;
            }
            ('C', Some('A' | 'U' | 'O' | 'I' | 'E')) => {
                out.push('K');
                at += 1;
            }
            _ => {
                out.push(c);
                at += 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filter() -> ProfanityFilter {
        ProfanityFilter::from_lists(
            "fuck\nshit\nbitch\nasses\nxx\n",
            "// comment\n\ndick\ncock\n",
            "good\nheel\n",
        )
    }

    #[test]
    fn disguises_and_sound_alikes_have_the_same_key() {
        let f = filter();
        for word in ["fuck", "phuk", "fuk", "phuck", "FUCK"] {
            assert_eq!(f.key_of(word), "FUK", "{word}");
        }
        for word in ["sh1t", "$hit", "shiiit"] {
            assert_eq!(f.key_of(word), "SHIT", "{word}");
        }
        assert_eq!(f.key_of("b1tch"), "BITCH");
        assert_eq!(f.key_of("city"), "KITY");
        assert_eq!(f.key_of("boxer"), "BOKSER");
        assert_eq!(f.key_of("fvvck"), "FFK");
    }

    #[test]
    fn words_are_flagged_by_key_by_the_whole_word_rule_and_by_contains_entries() {
        let f = filter();
        assert_eq!(f.flagged_text("hello phuk you"), "phuk");
        assert_eq!(f.flagged_text("ASS"), "ASS");
        assert_eq!(f.flagged_text("glass"), "");
        assert_eq!(f.flagged_text("Dickens"), "dick");
        assert_eq!(f.flagged_text("heel good"), "");
        assert_eq!(f.flagged_text("fvvck"), "");
        assert_eq!(f.flagged_text(""), "");
        assert_eq!(f.flagged_text("shit, cockpit"), "shit, cock");
    }

    #[test]
    fn spaced_letters_need_a_separator_before_and_after_and_skip_the_contains_test() {
        let f = filter();
        assert_eq!(f.flagged_text("x f u c k y"), "fuck");
        assert_eq!(f.flagged_text("a d i c k z"), "");
        assert!(
            !f.is_flagged("f u c k"),
            "the first and last letter fall out of the match"
        );
    }

    #[test]
    fn the_server_name_message_wraps_the_flagged_words() {
        let f = filter();
        assert_eq!(
            f.server_name_message("my fuck server").as_deref(),
            Some(
                "The word, letters or phrase fuck cannot be used during server creation. Please try again."
            )
        );
        assert_eq!(f.server_name_message("fine"), None);
    }

    #[test]
    fn odd_text_never_panics() {
        let f = filter();
        for text in [
            "\u{0}",
            "é中\u{1F600}",
            "   ",
            "$$$$",
            "@ @ @ @",
            "-'",
            &"a ".repeat(100),
        ] {
            let _ = f.flagged_text(text);
        }
    }
}
