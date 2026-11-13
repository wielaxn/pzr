//! The newspapers of the recent kind: a paper and its issues (spec: sim/item-oncreate.md OC9).

use super::books::split_list;
use super::rows::TableRow;

/// One paper with its issues in the order they come out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Newspaper {
	pub id: String,
	/// The issue ids, oldest first.
	pub issues: Vec<String>,
}

impl Newspaper {
	pub(super) fn from_row(row: &TableRow) -> Newspaper {
		Newspaper {
			id: row.id.clone(),
			issues: split_list(&row.b),
		}
	}
}
