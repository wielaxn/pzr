//! Cleaning a script file's text before its blocks are read: line ends become LF and `/* */` comments are removed.
//!
//! spec: data.scripts.grammar.001 rules 1 and 2.

use std::borrow::Cow;

const COMMENT_OPEN: &[u8] = b"/*";
const COMMENT_CLOSE: &[u8] = b"*/";

/// The text with every line end turned into one LF (rule 1: CRLF and a lone CR both end a line) and every closed
/// comment removed.
///
/// Rule 2: each `*/` closes the nearest `/*` before it that is still open, so comments inside comments are
/// removed with their outer comment; an opener that is never closed stays as ordinary text, and so does a closer
/// with no opener. Returns the input unchanged (no copy) when there is nothing to change.
pub fn clean_script_text(text: &str) -> Cow<'_, str> {
    let lines = normalise_line_ends(text);
    let removed = removed_ranges(lines.as_bytes());
    if removed.is_empty() {
        return lines;
    }
    Cow::Owned(copy_without(&lines, &removed))
}

/// Rule 1: the file is read line by line, so CRLF and a lone CR each become one LF.
fn normalise_line_ends(text: &str) -> Cow<'_, str> {
    if !text.contains('\r') {
        return Cow::Borrowed(text);
    }
    Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
}

/// Byte ranges of the closed comments, outermost only, in order.
fn removed_ranges(bytes: &[u8]) -> Vec<(usize, usize)> {
    let mut open_at: Vec<usize> = Vec::new();
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let rest = &bytes[i..];
        if rest.starts_with(COMMENT_CLOSE) && !open_at.is_empty() {
            let start = open_at.pop().unwrap_or(i);
            let end = i + COMMENT_CLOSE.len();
            // Ranges of inner comments lie inside this one; keep only the outermost.
            while ranges.last().is_some_and(|&(s, _)| s >= start) {
                ranges.pop();
            }
            ranges.push((start, end));
            i = end;
        } else if rest.starts_with(COMMENT_CLOSE) {
            i += COMMENT_CLOSE.len();
        } else if rest.starts_with(COMMENT_OPEN) {
            open_at.push(i);
            i += COMMENT_OPEN.len();
        } else {
            i += 1;
        }
    }
    ranges
}

/// The text without the given byte ranges. Ranges start and end on ASCII bytes, so cutting there never splits a
/// UTF-8 character.
fn copy_without(text: &str, removed: &[(usize, usize)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut kept_from = 0;
    for &(start, end) in removed {
        out.push_str(&text[kept_from..start]);
        kept_from = end;
    }
    out.push_str(&text[kept_from..]);
    out
}

/// Trims the characters the game treats as surrounding whitespace in keys, values and headers: every character
/// at or below the space character (space, tab, newline and other control characters).
pub fn trim_script(text: &str) -> &str {
    text.trim_matches(|c: char| c <= ' ')
}

/// A value cut at `;` the way list values are in the vehicle, character and small-kind specs: every piece is kept,
/// even an empty one in the middle, but empty pieces at the end are dropped, and a value without any `;` is one
/// piece (so an empty value is one empty piece). The pieces are not trimmed.
pub fn split_list(value: &str) -> Vec<&str> {
    if !value.contains(';') {
        return vec![value];
    }
    let mut pieces: Vec<&str> = value.split(';').collect();
    while pieces.last().is_some_and(|piece| piece.is_empty()) {
        pieces.pop();
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_keep_middle_empties_and_drop_trailing_ones() {
        assert_eq!(split_list("A; B ;;C"), vec!["A", " B ", "", "C"]);
        assert_eq!(split_list("A;B;;"), vec!["A", "B"]);
        assert_eq!(split_list(""), vec![""]);
        assert!(split_list(";").is_empty());
    }

    #[test]
    fn block_comment_is_removed_anywhere() {
        assert_eq!(clean_script_text("a = /* c */ 3,"), "a =  3,");
    }

    #[test]
    fn comment_inside_comment_goes_with_the_outer_one() {
        assert_eq!(clean_script_text("x /* a /* b */ c */ y"), "x  y");
    }

    #[test]
    fn unclosed_opener_stays_as_text() {
        assert_eq!(clean_script_text("x /* never closed"), "x /* never closed");
        assert_eq!(clean_script_text("/* a */ b /* c"), " b /* c");
    }

    #[test]
    fn closer_without_opener_stays_as_text() {
        assert_eq!(clean_script_text("a */ b"), "a */ b");
    }

    #[test]
    fn line_comment_marker_is_not_a_comment() {
        assert_eq!(clean_script_text("a = 1, // b = 2,"), "a = 1, // b = 2,");
    }

    #[test]
    fn every_line_end_becomes_one_line_feed() {
        assert_eq!(clean_script_text("a\r\nb\rc\n"), "a\nb\nc\n");
    }

    #[test]
    fn text_without_comments_is_not_copied() {
        assert!(matches!(clean_script_text("plain"), Cow::Borrowed(_)));
    }

    #[test]
    fn trimming_removes_control_characters_but_keeps_inner_text() {
        assert_eq!(trim_script(" \t line1\n   line2 \n"), "line1\n   line2");
    }
}
