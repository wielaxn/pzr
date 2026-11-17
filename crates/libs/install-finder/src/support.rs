//! The support table: which builds the engine accepts and how well (spec PM10.1). This crate holds the lookup only; the table's rows
//! beyond the pinned build come from the class crawl (task PZR-MODS-8H). The pinned build's row is `supported` by definition.

use crate::pin::Pin;

/// How well the engine's Lua classes cover a build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupportClass {
	Supported,
	Partly,
	Unsupported,
}

/// One build family: the Steam build ids and jar hashes known to carry a version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupportRow {
	pub version: String,
	pub build_ids: Vec<String>,
	pub jar_sha256: Vec<String>,
	pub class: SupportClass,
}

/// The rows the engine knows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SupportTable {
	rows: Vec<SupportRow>,
}

impl SupportTable {
	/// A table of the given rows.
	pub fn new(rows: Vec<SupportRow>) -> Self {
		Self { rows }
	}

	/// The table with the pinned build as its only row.
	pub fn pinned_only(pin: &Pin<'_>) -> Self {
		Self::new(vec![SupportRow {
			version: pin.version.to_string(),
			build_ids: vec![pin.build_id.to_string()],
			jar_sha256: vec![pin.jar_sha256.to_string()],
			class: SupportClass::Supported,
		}])
	}

	/// The row that lists a Steam build id.
	pub fn by_build_id(&self, build_id: &str) -> Option<&SupportRow> {
		self.rows
			.iter()
			.find(|row| row.build_ids.iter().any(|known| known == build_id))
	}

	/// The row that lists a jar hash.
	pub fn by_jar_sha256(&self, sha256: &str) -> Option<&SupportRow> {
		self.rows.iter().find(|row| {
			row.jar_sha256
				.iter()
				.any(|known| known.eq_ignore_ascii_case(sha256))
		})
	}
}
