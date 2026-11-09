//! The line reader of the text model format: comment lines start with `#`, every other non-blank line is data.

use crate::ModelError;
use crate::decimal::plain_float;

pub(super) struct DataLines<'a> {
	lines: std::str::Lines<'a>,
	/// The number of lines read so far, for error messages (`offset` of an error is the line number here).
	line_number: usize,
}

impl<'a> DataLines<'a> {
	pub(super) fn new(text: &'a str) -> Self {
		Self {
			lines: text.lines(),
			line_number: 0,
		}
	}

	/// The first line of the file, which carries the kind of the model.
	pub(super) fn first_line(&mut self) -> Option<&'a str> {
		self.line_number += 1;
		self.lines.next()
	}

	/// The next data line, `None` at the end of the file.
	pub(super) fn next_optional(&mut self) -> Option<&'a str> {
		for line in self.lines.by_ref() {
			self.line_number += 1;
			let line = line.trim();
			if !line.is_empty() && !line.starts_with('#') {
				return Some(line);
			}
		}
		None
	}

	/// True when a data line follows (nothing is consumed).
	pub(super) fn has_more(&self) -> bool {
		self.lines.clone().any(|line| {
			let line = line.trim();
			!line.is_empty() && !line.starts_with('#')
		})
	}

	/// The next data line.
	pub(super) fn next(&mut self, what: &'static str) -> Result<&'a str, ModelError> {
		self.next_optional().ok_or(ModelError::UnexpectedEnd {
			what,
			offset: self.line_number,
		})
	}

	pub(super) fn unsigned(&mut self, what: &'static str) -> Result<u32, ModelError> {
		let line = self.next(what)?;
		line.parse().map_err(|_| self.bad_number(what))
	}

	pub(super) fn float(&mut self, what: &'static str) -> Result<f32, ModelError> {
		let line = self.next(what)?;
		parse_float(line).ok_or_else(|| self.bad_number(what))
	}

	/// A line of `N` comma-separated floats.
	pub(super) fn floats<const N: usize>(
		&mut self,
		what: &'static str,
	) -> Result<[f32; N], ModelError> {
		let line = self.next(what)?;
		let mut out = [0.0; N];
		let mut parts = line.split(',');
		for slot in &mut out {
			let part = parts.next().ok_or_else(|| self.bad_number(what))?;
			*slot = parse_float(part.trim()).ok_or_else(|| self.bad_number(what))?;
		}
		Ok(out)
	}

	/// A line of `N` comma-separated unsigned integers.
	pub(super) fn unsigneds<const N: usize>(
		&mut self,
		what: &'static str,
	) -> Result<[u32; N], ModelError> {
		let line = self.next(what)?;
		let mut out = [0; N];
		let mut parts = line.split(',');
		for slot in &mut out {
			let part = parts.next().ok_or_else(|| self.bad_number(what))?;
			*slot = part.trim().parse().map_err(|_| self.bad_number(what))?;
		}
		Ok(out)
	}

	/// Four lines of four floats: a matrix.
	pub(super) fn matrix(&mut self, what: &'static str) -> Result<[f32; 16], ModelError> {
		let mut out = [0.0; 16];
		for row in 0..4 {
			let values = self.floats::<4>(what)?;
			out[row * 4..row * 4 + 4].copy_from_slice(&values);
		}
		Ok(out)
	}

	pub(super) fn bad_number(&self, what: &'static str) -> ModelError {
		ModelError::BadNumber {
			what,
			offset: self.line_number,
		}
	}

	pub(super) fn unexpected(&self, what: &'static str) -> ModelError {
		ModelError::Unexpected {
			what,
			offset: self.line_number,
		}
	}
}

/// A float from the whole of `text`: the plain decimal shape on the fast path, anything else (an exponent, `nan`) the general way.
fn parse_float(text: &str) -> Option<f32> {
	match plain_float(text.as_bytes()) {
		Some((value, length)) if length == text.len() => Some(value),
		_ => text.parse().ok(),
	}
}
