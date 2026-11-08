//! The rows of the tab separated tables the crate includes at build time (the files in `spec/data/*.tsv`).

/// Data rows of a spec TSV: comment lines and the header row left out.
pub fn table_rows(table: &str) -> impl Iterator<Item = Vec<&str>> {
	table
		.lines()
		.filter(|line| !line.starts_with('#') && !line.trim().is_empty())
		.skip(1)
		.map(|line| line.split('\t').collect())
}
