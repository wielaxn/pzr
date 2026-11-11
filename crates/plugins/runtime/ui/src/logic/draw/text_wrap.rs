//! `WrapText`: a string broken into lines that fit a width (spec/ui/fonts-and-text.md F15). Strings are cut and joined in UTF-16 units, as the
//! measuring reads them (F7).

use pz_assets::LoadedFont;

use super::text_measure::measure_width;

/// The shortest piece a word wider than the whole width is cut into (F15 step 4).
const SHORTEST_PIECE: usize = 5;
/// The mark a cut word's pieces end with (all but the last).
const CUT_MARK: u16 = b'-' as u16;
const LINE_FEED: u16 = 10;
const CARRIAGE_RETURN: u16 = 13;
const SPACE: u16 = 32;

type Units = Vec<u16>;

/// The lines of `text` that fit `max_width` (F15). With `max_lines` above 0 and more lines produced, the first `max_lines` are kept and the suffix is
/// put on the last of them: after it when the space left is at least the suffix's width, over its last characters otherwise.
pub fn wrap_text(
	font: &LoadedFont,
	text: &str,
	max_width: i32,
	max_lines: i32,
	suffix: &str,
) -> String {
	let width_of = |units: &[u16]| measure_width(font, &String::from_utf16_lossy(units));
	let mut lines = Vec::new();
	for line in split_lines(&text.encode_utf16().collect::<Units>()) {
		if width_of(&line) <= max_width {
			lines.push(line);
		} else {
			lines.extend(wrap_line(&line, max_width, &width_of));
		}
	}
	let suffix: Units = suffix.encode_utf16().collect();
	if max_lines > 0 && lines.len() > max_lines as usize {
		lines.truncate(max_lines as usize);
		put_suffix(&mut lines, &suffix, max_width, &width_of);
	}
	String::from_utf16_lossy(&join(&lines, LINE_FEED))
}

/// The lines of the text: split at a line feed with an optional carriage return before it; the empty lines at the end are dropped, and a string of
/// nothing else gives no line (F15 step 1). The empty string is one empty line.
fn split_lines(text: &[u16]) -> Vec<Units> {
	if text.is_empty() {
		return vec![Units::new()];
	}
	let mut lines: Vec<Units> = text
		.split(|unit| *unit == LINE_FEED)
		.map(|line| line.strip_suffix(&[CARRIAGE_RETURN]).unwrap_or(line).to_vec())
		.collect();
	drop_trailing_empty(&mut lines);
	lines
}

fn drop_trailing_empty(pieces: &mut Vec<Units>) {
	while pieces.last().is_some_and(Vec::is_empty) {
		pieces.pop();
	}
}

/// One line wider than the width, filled greedily word by word (F15 steps 3 and 4).
fn wrap_line(
	line: &[u16],
	max_width: i32,
	width_of: &dyn Fn(&[u16]) -> i32,
) -> Vec<Units> {
	let space = width_of(&[SPACE]);
	let mut words: Vec<Units> = line.split(|unit| *unit == SPACE).map(<[u16]>::to_vec).collect();
	drop_trailing_empty(&mut words);
	let (mut out, mut current, mut length): (Vec<Units>, Vec<Units>, i32) =
		(Vec::new(), Vec::new(), 0);
	let last = words.len().saturating_sub(1);
	for (at, word) in words.into_iter().enumerate() {
		let width = width_of(&word);
		if length + width <= max_width {
			length += width + space;
			current.push(word);
		} else if !current.is_empty() {
			out.push(join(&current, SPACE));
			length = width + space;
			current = vec![word];
		} else {
			let (pieces, rest) = cut_word(&word, max_width, length + width);
			out.extend(pieces);
			length = width_of(&rest) + space;
			current.push(rest);
		}
		if at == last {
			out.push(join(&current, SPACE));
			current.clear();
			length = 0;
		}
	}
	out
}

/// A word wider than the whole width, cut into pieces that end with a mark; the last piece is returned apart, for the next line to start with
/// (F15 step 4). A piece is at least [`SHORTEST_PIECE`] units long.
fn cut_word(
	word: &[u16],
	max_width: i32,
	word_width: i32,
) -> (Vec<Units>, Units) {
	if word.is_empty() {
		return (Vec::new(), Units::new());
	}
	let fitting = (f64::from(max_width) / f64::from(word_width) * word.len() as f64).floor() as i64;
	let piece_len = ((fitting - 1).max(SHORTEST_PIECE as i64)) as usize;
	let count = word.len().div_ceil(piece_len);
	let pieces: Vec<Units> = word
		.chunks(piece_len)
		.take(count - 1)
		.map(|piece| piece.iter().copied().chain([CUT_MARK]).collect())
		.collect();
	let rest = word.chunks(piece_len).last().map(<[u16]>::to_vec).unwrap_or_default();
	(pieces, rest)
}

/// F15 step 6: the suffix after the last kept line when the width has room for it, else over the line's last characters.
fn put_suffix(
	lines: &mut [Units],
	suffix: &[u16],
	max_width: i32,
	width_of: &dyn Fn(&[u16]) -> i32,
) {
	let Some(last) = lines.last_mut() else {
		return;
	};
	if max_width - width_of(last) < width_of(suffix) {
		last.truncate(last.len().saturating_sub(suffix.len()));
	}
	last.extend_from_slice(suffix);
}

fn join(
	pieces: &[Units],
	separator: u16,
) -> Units {
	let mut joined = Units::new();
	for (at, piece) in pieces.iter().enumerate() {
		if at > 0 {
			joined.push(separator);
		}
		joined.extend_from_slice(piece);
	}
	joined
}

#[cfg(test)]
mod tests {
	use super::super::text_measure::tests::small_font;
	use super::*;

	/// The font of the measuring tests has `a` (advance 5, drawn 4), `b` (6, 5) and the space (3); every other unit measures nothing.
	fn wrapped(
		text: &str,
		width: i32,
	) -> String {
		wrap_text(&small_font(), text, width, -1, "")
	}

	#[test]
	fn a_line_that_fits_is_kept_and_trailing_empty_lines_go() {
		assert_eq!(wrapped("ab", 20), "ab");
		assert_eq!(wrapped("ab\n\n", 20), "ab");
		assert_eq!(wrapped("", 20), "");
		assert_eq!(wrapped("a\r\nb", 20), "a\nb");
	}

	#[test]
	fn words_fill_a_line_while_they_fit() {
		// a is 5 wide, a space 3: "a a" is 5 + 3 + 5... measured as 5 + 3 + 4 (last glyph by its drawn width) = 12.
		assert_eq!(wrapped("a a a a", 12), "a a\na a");
	}

	#[test]
	fn a_word_wider_than_the_line_is_cut_into_marked_pieces() {
		let text = "a".repeat(30);
		let cut = wrapped(&text, 20);
		let lines: Vec<&str> = cut.split('\n').collect();
		assert!(lines.len() > 1);
		assert!(lines[..lines.len() - 1].iter().all(|line| line.ends_with('-')));
		assert_eq!(cut.replace("-\n", ""), text);
	}

	#[test]
	fn more_lines_than_allowed_end_in_the_suffix() {
		let font = small_font();
		assert_eq!(wrap_text(&font, "a\na\na", 40, 2, "b"), "a\nab");
	}
}
