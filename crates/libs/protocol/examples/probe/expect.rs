//! Checking a run against an expectation file (`tools/protocol/expected/*.json`), like `roundtrip.py --expect`.

use std::path::Path;

use serde_json::Value;

use crate::analysis::Analysis;

/// Reads the expectation file and lists where the run falls short: a type must have the expected packet count, decode
/// at least as many packets completely, and decode at least as many packets in total (full or with a tail).
pub fn differences(analysis: &Analysis, path: &Path) -> Result<Vec<String>, String> {
	let text = std::fs::read_to_string(path)
		.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	let expected: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
	let types = expected["types"]
		.as_object()
		.ok_or("expectation file has no \"types\" object")?;
	let mut problems = Vec::new();
	for (key, want) in types {
		let [packets, full, partial] = ["packets", "full", "partial"].map(|f| count(want, f));
		let Some(have) = find(analysis, key) else {
			problems.push(format!(
				"{key}: not in the capture (expected {packets} packets)"
			));
			continue;
		};
		if have.packets != packets {
			problems.push(format!(
				"{key}: {} packets, expected {packets}",
				have.packets
			));
		}
		if have.full < full {
			problems.push(format!(
				"{key}: {} fully decoded, expected at least {full}",
				have.full
			));
		}
		if have.full + have.partial < full + partial {
			problems.push(format!(
				"{key}: {} decoded, expected at least {}",
				have.full + have.partial,
				full + partial
			));
		}
	}
	Ok(problems)
}

fn count(value: &Value, field: &str) -> usize {
	value[field].as_u64().unwrap_or(0) as usize
}

fn find<'a>(analysis: &'a Analysis, key: &str) -> Option<&'a crate::analysis::Coverage> {
	analysis
		.coverage
		.iter()
		.find(|((direction, id), _)| format!("{} {id}", direction.short_name()) == key)
		.map(|(_, coverage)| coverage)
}
