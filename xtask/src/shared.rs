//! The sync guard of the second tree (docs/design/ecs.md 12.3a): `crates1/TAKEN_OVER.tsv` lists every file copied from the old
//! tree into the new one, with the git blob id of the old file when the row was last checked. While both trees exist a fix made in an
//! old file must reach its copy, so the check fails when an old file changed and its row was not updated.
//!
//! Columns, separated by tabs: old path, new path, old blob id, mode (`identical` or `edited`), reason (required for `edited`).
//! Lines that are empty or start with `#` are ignored. Paths are relative to the repository root.

use std::collections::BTreeMap;

/// The mode of a row: the copy is byte for byte the old file, or it was edited on purpose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
	Identical,
	Edited,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
	pub old_path: String,
	pub new_path: String,
	pub old_blob: String,
	pub mode: Mode,
	pub reason: String,
}

const COLUMNS: usize = 5;

/// Reads the table. An error names the line.
pub fn parse(text: &str) -> Result<Vec<Row>, String> {
	let mut rows = Vec::new();
	for (index, line) in text.lines().enumerate() {
		if line.trim().is_empty() || line.starts_with('#') {
			continue;
		}
		let fields: Vec<&str> = line.split('\t').collect();
		if fields.len() != COLUMNS {
			return Err(format!(
				"TAKEN_OVER.tsv line {}: {} tab-separated columns, expected {COLUMNS}",
				index + 1,
				fields.len()
			));
		}
		let mode = match fields[3] {
			"identical" => Mode::Identical,
			"edited" => Mode::Edited,
			other => {
				return Err(format!(
					"TAKEN_OVER.tsv line {}: mode `{other}` is not identical or edited",
					index + 1
				));
			}
		};
		rows.push(Row {
			old_path: fields[0].to_owned(),
			new_path: fields[1].to_owned(),
			old_blob: fields[2].to_owned(),
			mode,
			reason: fields[4].to_owned(),
		});
	}
	Ok(rows)
}

/// Checks every row against the blob ids of the files as they are now (`blobs` maps a path to its id; a missing path is a
/// missing file). Returns the violations.
pub fn check(rows: &[Row], blobs: &BTreeMap<String, String>) -> Vec<String> {
	let mut violations = Vec::new();
	for row in rows {
		let Some(old_now) = blobs.get(&row.old_path) else {
			violations.push(format!(
				"{}: the old file is missing (moved or deleted? update the row)",
				row.old_path
			));
			continue;
		};
		if *old_now != row.old_blob {
			violations.push(format!(
				"{}: the old file changed since the row was checked (row {}, now {old_now}): mirror the change into {} and update the row",
				row.old_path, row.old_blob, row.new_path
			));
		}
		let Some(new_now) = blobs.get(&row.new_path) else {
			violations.push(format!("{}: the new file is missing", row.new_path));
			continue;
		};
		match row.mode {
			Mode::Identical if new_now != old_now => violations.push(format!(
				"{}: marked identical but differs from {}; mark it `edited` with a reason",
				row.new_path, row.old_path
			)),
			Mode::Edited if row.reason.trim().is_empty() => violations.push(format!(
				"{}: marked edited without a reason (the fifth column)",
				row.new_path
			)),
			_ => {}
		}
	}
	violations
}

/// The rows with the old blob brought up to date for every `identical` row whose copy equals the old file now (the copy was
/// brought up to date by hand). Edited rows are never touched: whoever edited them reads the change and rewrites the id.
pub fn refreshed(rows: &[Row], blobs: &BTreeMap<String, String>) -> Vec<Row> {
	rows.iter()
		.map(|row| {
			let same_now = blobs.get(&row.old_path).is_some()
				&& blobs.get(&row.old_path) == blobs.get(&row.new_path);
			match (row.mode, blobs.get(&row.old_path)) {
				(Mode::Identical, Some(old_now)) if same_now => Row {
					old_blob: old_now.clone(),
					..row.clone()
				},
				_ => row.clone(),
			}
		})
		.collect()
}

/// The table as text, with the leading comment lines of `original` kept.
pub fn render(original: &str, rows: &[Row]) -> String {
	let mut text: String = original
		.lines()
		.take_while(|line| line.starts_with('#'))
		.map(|line| format!("{line}\n"))
		.collect();
	for row in rows {
		let mode = match row.mode {
			Mode::Identical => "identical",
			Mode::Edited => "edited",
		};
		text += &format!(
			"{}\t{}\t{}\t{mode}\t{}\n",
			row.old_path, row.new_path, row.old_blob, row.reason
		);
	}
	text
}

#[cfg(test)]
mod tests {
	use super::*;

	fn blobs(list: &[(&str, &str)]) -> BTreeMap<String, String> {
		list.iter()
			.map(|(p, b)| (p.to_string(), b.to_string()))
			.collect()
	}

	const TABLE: &str = "# comment\n\ncrates/a/src/x.rs\tcrates1/plugins/p/src/logic/x.rs\taaa\tidentical\t\ncrates/a/src/y.rs\tcrates1/plugins/p/src/logic/y.rs\tbbb\tedited\tuses Handle\n";

	#[test]
	fn parses_rows_and_ignores_comments_and_blank_lines() {
		let rows = parse(TABLE).unwrap();
		assert_eq!(rows.len(), 2);
		assert_eq!(rows[0].mode, Mode::Identical);
		assert_eq!(rows[1].reason, "uses Handle");
	}

	#[test]
	fn rejects_wrong_column_count_and_unknown_mode() {
		assert!(
			parse("a\tb\tc\tidentical\n")
				.unwrap_err()
				.contains("line 1")
		);
		assert!(
			parse("a\tb\tc\tsame\t\n")
				.unwrap_err()
				.contains("mode `same`")
		);
	}

	#[test]
	fn a_table_whose_files_are_unchanged_passes() {
		let rows = parse(TABLE).unwrap();
		let now = blobs(&[
			("crates/a/src/x.rs", "aaa"),
			("crates1/plugins/p/src/logic/x.rs", "aaa"),
			("crates/a/src/y.rs", "bbb"),
			("crates1/plugins/p/src/logic/y.rs", "zzz"),
		]);
		assert!(check(&rows, &now).is_empty());
	}

	#[test]
	fn a_changed_old_file_fails_until_the_row_is_updated() {
		let rows = parse(TABLE).unwrap();
		let now = blobs(&[
			("crates/a/src/x.rs", "a2"),
			("crates1/plugins/p/src/logic/x.rs", "aaa"),
			("crates/a/src/y.rs", "bbb"),
			("crates1/plugins/p/src/logic/y.rs", "zzz"),
		]);
		let found = check(&rows, &now);
		assert!(
			found.iter().any(|m| m.contains("old file changed")),
			"{found:?}"
		);
		assert!(
			found
				.iter()
				.any(|m| m.contains("marked identical but differs")),
			"{found:?}"
		);
	}

	#[test]
	fn missing_files_and_missing_reasons_fail() {
		let rows = parse("a\tb\t1\tedited\t\n").unwrap();
		let found = check(&rows, &blobs(&[("a", "1")]));
		assert_eq!(found, vec!["b: the new file is missing".to_owned()]);
		let found = check(&rows, &blobs(&[("a", "1"), ("b", "2")]));
		assert_eq!(found.len(), 1);
		assert!(found[0].contains("without a reason"));
		assert!(
			check(&rows, &blobs(&[("b", "2")]))
				.iter()
				.any(|m| m.contains("old file is missing"))
		);
	}

	#[test]
	fn refresh_updates_identical_rows_whose_copy_was_brought_up_to_date() {
		let rows = parse(TABLE).unwrap();
		let now = blobs(&[
			("crates/a/src/x.rs", "a2"),
			("crates1/plugins/p/src/logic/x.rs", "a2"),
			("crates/a/src/y.rs", "b2"),
			("crates1/plugins/p/src/logic/y.rs", "zzz"),
		]);
		let updated = refreshed(&rows, &now);
		assert_eq!(updated[0].old_blob, "a2");
		assert_eq!(updated[1].old_blob, "bbb");
		assert!(render(TABLE, &updated).starts_with("# comment\n"));
	}
}
