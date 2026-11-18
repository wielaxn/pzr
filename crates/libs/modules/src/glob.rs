//! The path globs of a module manifest (spec/mods/pzr-layout.md PM2.7, "Glob syntax").
//!
//! `*` is any run of characters except `/`; `**` as a whole path segment is any number of folders including none; `?` is one character
//! except `/`; `[abc]` and `[a-c]` are a class and `[!abc]` a negated class. There is no alternation and no escape. Matching ignores ASCII case,
//! as the stock's paths do. A pattern is relative to the module folder and uses `/` as the separator.

use std::fmt;

/// Why a pattern is not valid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlobError {
	Empty,
	/// Starts with a separator or names a drive.
	Absolute,
	/// A `..` segment.
	ParentSegment,
	/// Two separators in a row, or a separator at the end.
	EmptySegment,
	/// `**` with other characters in its segment (`a**b`).
	DoubleStarInSegment,
	/// `[]` or `[!]`: a class that holds nothing.
	EmptyClass,
	/// A `[` with no `]`.
	UnclosedClass,
	/// A range written backwards (`[c-a]`).
	BackwardsRange,
}

impl fmt::Display for GlobError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let text = match self {
			GlobError::Empty => "the pattern is empty",
			GlobError::Absolute => {
				"the pattern is absolute; it must be relative to the module folder"
			}
			GlobError::ParentSegment => "the pattern has a `..` segment",
			GlobError::EmptySegment => "the pattern has an empty path segment",
			GlobError::DoubleStarInSegment => "`**` must be a whole path segment",
			GlobError::EmptyClass => "the pattern has an empty character class",
			GlobError::UnclosedClass => "the pattern has a `[` with no closing `]`",
			GlobError::BackwardsRange => "a character range runs backwards",
		};
		f.write_str(text)
	}
}

impl std::error::Error for GlobError {}

/// One part of a path segment's pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
	Literal(char),
	/// `?`
	AnyOne,
	/// `*`
	AnyRun,
	Class {
		negated: bool,
		ranges: Vec<(char, char)>,
	},
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Segment {
	/// `**`
	AnyFolders,
	Pattern(Vec<Token>),
}

/// A parsed pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Glob {
	source: String,
	segments: Vec<Segment>,
}

impl Glob {
	/// Reads a pattern; the error says what is wrong with it.
	pub fn parse(pattern: &str) -> Result<Glob, GlobError> {
		if pattern.is_empty() {
			return Err(GlobError::Empty);
		}
		if is_absolute(pattern) {
			return Err(GlobError::Absolute);
		}
		let segments = pattern
			.split('/')
			.map(parse_segment)
			.collect::<Result<Vec<_>, _>>()?;
		Ok(Glob {
			source: pattern.to_owned(),
			segments,
		})
	}

	/// The pattern as written.
	pub fn source(&self) -> &str {
		&self.source
	}

	/// True when the whole relative path (`/` separated) matches, ignoring ASCII case.
	pub fn matches(&self, path: &str) -> bool {
		let lowered = path.to_ascii_lowercase();
		let parts: Vec<&str> = lowered.split('/').collect();
		matches_segments(&self.segments, &parts)
	}
}

fn is_absolute(pattern: &str) -> bool {
	let mut chars = pattern.chars();
	let first = chars.next();
	let second = chars.next();
	first == Some('/')
		|| first == Some('\\')
		|| (first.is_some_and(|c| c.is_ascii_alphabetic()) && second == Some(':'))
}

fn parse_segment(segment: &str) -> Result<Segment, GlobError> {
	match segment {
		"" => Err(GlobError::EmptySegment),
		".." => Err(GlobError::ParentSegment),
		"**" => Ok(Segment::AnyFolders),
		_ if segment.contains("**") => Err(GlobError::DoubleStarInSegment),
		_ => parse_tokens(segment).map(Segment::Pattern),
	}
}

fn parse_tokens(segment: &str) -> Result<Vec<Token>, GlobError> {
	let chars: Vec<char> = segment.chars().collect();
	let mut tokens = Vec::new();
	let mut at = 0;
	while at < chars.len() {
		match chars[at] {
			'*' => tokens.push(Token::AnyRun),
			'?' => tokens.push(Token::AnyOne),
			'[' => {
				let (class, used) = parse_class(&chars[at + 1..])?;
				tokens.push(class);
				at += used;
			}
			other => tokens.push(Token::Literal(other.to_ascii_lowercase())),
		}
		at += 1;
	}
	Ok(tokens)
}

/// Reads a class from the characters after its `[`; gives the class and the number of those characters it used, the closing `]` included.
fn parse_class(after_bracket: &[char]) -> Result<(Token, usize), GlobError> {
	let negated = after_bracket.first() == Some(&'!');
	let start = usize::from(negated);
	let end = after_bracket[start..]
		.iter()
		.position(|&c| c == ']')
		.map(|at| at + start)
		.ok_or(GlobError::UnclosedClass)?;
	let body = &after_bracket[start..end];
	if body.is_empty() {
		return Err(GlobError::EmptyClass);
	}
	let ranges = class_ranges(body)?;
	Ok((Token::Class { negated, ranges }, end + 1))
}

fn class_ranges(body: &[char]) -> Result<Vec<(char, char)>, GlobError> {
	let mut ranges = Vec::new();
	let mut at = 0;
	while at < body.len() {
		let low = body[at].to_ascii_lowercase();
		if body.get(at + 1) == Some(&'-') && at + 2 < body.len() {
			let high = body[at + 2].to_ascii_lowercase();
			if high < low {
				return Err(GlobError::BackwardsRange);
			}
			ranges.push((low, high));
			at += 3;
		} else {
			ranges.push((low, low));
			at += 1;
		}
	}
	Ok(ranges)
}

fn matches_segments(pattern: &[Segment], path: &[&str]) -> bool {
	match pattern.split_first() {
		None => path.is_empty(),
		Some((Segment::AnyFolders, rest)) => {
			(0..=path.len()).any(|skip| matches_segments(rest, &path[skip..]))
		}
		Some((Segment::Pattern(tokens), rest)) => path
			.split_first()
			.is_some_and(|(name, tail)| matches_name(tokens, name) && matches_segments(rest, tail)),
	}
}

fn matches_name(tokens: &[Token], name: &str) -> bool {
	let chars: Vec<char> = name.chars().collect();
	matches_tokens(tokens, &chars)
}

fn matches_tokens(tokens: &[Token], text: &[char]) -> bool {
	match tokens.split_first() {
		None => text.is_empty(),
		Some((Token::AnyRun, rest)) => {
			(0..=text.len()).any(|skip| matches_tokens(rest, &text[skip..]))
		}
		Some((token, rest)) => text
			.split_first()
			.is_some_and(|(&c, tail)| token_accepts(token, c) && matches_tokens(rest, tail)),
	}
}

fn token_accepts(token: &Token, c: char) -> bool {
	match token {
		Token::Literal(literal) => *literal == c,
		Token::AnyOne => true,
		Token::AnyRun => true,
		Token::Class { negated, ranges } => {
			let inside = ranges.iter().any(|&(low, high)| low <= c && c <= high);
			inside != *negated
		}
	}
}
