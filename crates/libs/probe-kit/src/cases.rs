//! The tab separated cases file of a harness whose rows name mods: `id`, `kind`, the mods (`;` separated, `-` for
//! none), then the kind's own cells. A cell written as `"text"` is the text inside the quotes, so that an empty or
//! blank name can be written. Lines that are blank or start with `#` are skipped.

use std::path::Path;

/// One row of the cases file.
pub struct Case {
	pub id: String,
	pub kind: String,
	pub mods: Vec<String>,
	/// The kind-specific cells, quotes removed.
	pub cells: Vec<String>,
}

/// The rows of the cases file, in file order.
pub fn read_cases(path: &Path) -> Result<Vec<Case>, String> {
	let text = std::fs::read_to_string(path)
		.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	let mut cases = Vec::new();
	for line in text
		.lines()
		.filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
	{
		let cells: Vec<&str> = line.split('\t').collect();
		let [id, kind, mods, rest @ ..] = cells.as_slice() else {
			return Err(format!("bad cases line: {line}"));
		};
		cases.push(Case {
			id: (*id).to_owned(),
			kind: (*kind).to_owned(),
			mods: mods
				.split(';')
				.filter(|m| !m.is_empty() && *m != "-")
				.map(str::to_owned)
				.collect(),
			cells: rest.iter().map(|c| unquote(c)).collect(),
		});
	}
	Ok(cases)
}

fn unquote(cell: &str) -> String {
	cell.strip_prefix('"')
		.and_then(|rest| rest.strip_suffix('"'))
		.unwrap_or(cell)
		.to_owned()
}
