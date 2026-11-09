//! The package count that the map for agents states must equal the number of members of the engine workspace.

/// The text that comes before the count in `AGENTS.md` (read as `CLAUDE.md` too, a symlink).
const COUNT_PREFIX: &str = "one Cargo workspace of ";

/// The text that comes after the count.
const COUNT_SUFFIX: &str = " packages";

/// The number of packages listed in the `members` array of a workspace manifest.
pub fn members_count(manifest: &str) -> Option<usize> {
	let after = manifest.split_once("members = [")?.1;
	let list = after.split_once(']')?.0;
	Some(
		list.lines()
			.filter(|line| line.trim_start().starts_with('"'))
			.count(),
	)
}

/// The package count that the map for agents states.
pub fn stated_count(agents: &str) -> Option<usize> {
	let after = agents.split_once(COUNT_PREFIX)?.1;
	let (number, _) = after.split_once(COUNT_SUFFIX)?;
	number.trim().parse().ok()
}

/// The problems found: the map states no count, the manifest has no members, or the two numbers differ.
pub fn check(manifest: &str, agents: &str) -> Vec<String> {
	let (Some(members), Some(stated)) = (members_count(manifest), stated_count(agents)) else {
		return vec![
			"AGENTS.md or crates/Cargo.toml: the package count or the members list was not found"
				.to_owned(),
		];
	};
	if members == stated {
		return Vec::new();
	}
	vec![format!(
		"AGENTS.md states {stated} packages in the workspace, crates/Cargo.toml lists {members} members"
	)]
}

#[cfg(test)]
mod tests {
	use super::*;

	const MANIFEST: &str =
		"[workspace]\nmembers = [\n    \"core\",\n    \"libs/a\",\n]\n\n[workspace.package]\n";

	#[test]
	fn counts_the_members_of_the_array() {
		assert_eq!(members_count(MANIFEST), Some(2));
	}

	#[test]
	fn reads_the_stated_count() {
		assert_eq!(
			stated_count("| `crates/` | one Cargo workspace of 2 packages (own"),
			Some(2)
		);
		assert_eq!(stated_count("no count here"), None);
	}

	#[test]
	fn equal_counts_pass_and_different_ones_fail() {
		assert!(check(MANIFEST, "one Cargo workspace of 2 packages").is_empty());
		assert_eq!(
			check(MANIFEST, "one Cargo workspace of 3 packages").len(),
			1
		);
		assert_eq!(check(MANIFEST, "nothing").len(), 1);
	}

	#[test]
	fn the_repository_states_the_count_of_its_manifest() {
		let manifest = include_str!("../../crates/Cargo.toml");
		let agents = include_str!("../../AGENTS.md");
		assert!(
			check(manifest, agents).is_empty(),
			"{:?}",
			check(manifest, agents)
		);
	}
}
