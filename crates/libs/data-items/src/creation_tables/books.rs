//! The books: id, cover and subjects (spec: sim/item-oncreate.md OC7).

use super::rows::TableRow;

/// What cover a book has; a book that is `Both` suits every cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookCover {
	Hard,
	Soft,
	Both,
}

impl BookCover {
	fn from_text(text: &str) -> BookCover {
		match text {
			"HARDCOVER" => BookCover::Hard,
			"SOFTCOVER" => BookCover::Soft,
			_ => BookCover::Both,
		}
	}

	/// OC7: a cover matches when either side is `Both` or both are equal.
	pub fn matches(
		self,
		other: BookCover,
	) -> bool {
		self == BookCover::Both || other == BookCover::Both || self == other
	}
}

/// One book of the registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
	pub id: String,
	pub cover: BookCover,
	/// Subject ids, lower case, without a module.
	pub subjects: Vec<String>,
}

impl Book {
	pub(super) fn from_row(row: &TableRow) -> Book {
		Book {
			id: row.id.clone(),
			cover: BookCover::from_text(&row.a),
			subjects: split_list(&row.b),
		}
	}

	/// Whether the book has at least one of the subjects.
	pub fn has_any_subject(
		&self,
		subjects: &[String],
	) -> bool {
		subjects.iter().any(|wanted| self.subjects.contains(wanted))
	}
}

/// The elements of a comma separated cell.
pub(super) fn split_list(cell: &str) -> Vec<String> {
	cell.split(',').filter(|part| !part.is_empty()).map(str::to_owned).collect()
}
