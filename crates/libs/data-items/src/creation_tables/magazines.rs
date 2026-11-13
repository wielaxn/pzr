//! The subject magazines: id, first year and subjects (spec: sim/item-oncreate.md OC8).

use super::books::split_list;
use super::rows::TableRow;

/// One magazine of the registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Magazine {
	pub id: String,
	/// The magazine's own first year. No draw uses it (quirk Q337).
	pub first_year: i32,
	/// Subject ids in lower case, as the item scripts write them.
	pub subjects: Vec<String>,
}

impl Magazine {
	pub(super) fn from_row(row: &TableRow) -> Magazine {
		Magazine {
			id: row.id.clone(),
			first_year: row.a.parse().unwrap_or_default(),
			subjects: split_list(&row.b.to_ascii_lowercase()),
		}
	}

	/// Whether the magazine carries the subject.
	pub fn has_subject(
		&self,
		subject: &str,
	) -> bool {
		self.subjects.iter().any(|own| own == subject)
	}
}
