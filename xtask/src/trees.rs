//! The two source trees of the ECS port (docs/design/ecs.md section 12.2): `old` is `crates/`, the shipping tree, and `new` is
//! `crates1/`, the second Cargo workspace. `--tree old|new` (or the environment variable `PZR_TREE`) picks the one a task reads.

/// The environment variable that gives the default tree, the same one `tools/parity.py` reads.
pub const TREE_ENV: &str = "PZR_TREE";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tree {
	Old,
	New,
}

impl Tree {
	/// The folder of the tree's Cargo workspace, relative to the repository root.
	pub fn workspace_dir(self) -> &'static str {
		match self {
			Tree::Old => ".",
			Tree::New => "crates1",
		}
	}

	fn from_name(name: &str) -> Result<Tree, String> {
		match name {
			"old" => Ok(Tree::Old),
			"new" => Ok(Tree::New),
			other => Err(format!("unknown tree `{other}`; use old or new")),
		}
	}
}

/// Splits the command line (without the program name) into the tree and the other words. `--tree X` and `--tree=X` may stand
/// anywhere; the last one wins; with none the tree comes from `env_default` (the value of `PZR_TREE`), else `old`.
pub fn split_args(
	args: &[String],
	env_default: Option<&str>,
) -> Result<(Tree, Vec<String>), String> {
	let mut tree = None;
	let mut rest = Vec::new();
	let mut words = args.iter();
	while let Some(word) = words.next() {
		if word == "--tree" {
			let name = words.next().ok_or("--tree needs old or new")?;
			tree = Some(Tree::from_name(name)?);
		} else if let Some(name) = word.strip_prefix("--tree=") {
			tree = Some(Tree::from_name(name)?);
		} else {
			rest.push(word.clone());
		}
	}
	let tree = match (tree, env_default) {
		(Some(tree), _) => tree,
		(None, Some(name)) if !name.is_empty() => Tree::from_name(name)?,
		(None, _) => Tree::Old,
	};
	Ok((tree, rest))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn words(list: &[&str]) -> Vec<String> {
		list.iter().map(|w| w.to_string()).collect()
	}

	#[test]
	fn no_flag_means_the_old_tree() {
		let (tree, rest) = split_args(&words(&["check-deps"]), None).unwrap();
		assert_eq!((tree, rest), (Tree::Old, words(&["check-deps"])));
	}

	#[test]
	fn the_flag_may_stand_before_or_after_the_task() {
		let before = split_args(&words(&["--tree", "new", "check-deps"]), None).unwrap();
		let after = split_args(&words(&["check-deps", "--tree=new"]), None).unwrap();
		assert_eq!(before, (Tree::New, words(&["check-deps"])));
		assert_eq!(after, before);
	}

	#[test]
	fn the_environment_gives_the_default_and_the_flag_wins() {
		assert_eq!(
			split_args(&words(&["x"]), Some("new")).unwrap().0,
			Tree::New
		);
		let flagged = split_args(&words(&["--tree", "old", "x"]), Some("new")).unwrap();
		assert_eq!(flagged.0, Tree::Old);
		assert_eq!(split_args(&words(&["x"]), Some("")).unwrap().0, Tree::Old);
	}

	#[test]
	fn unknown_trees_and_a_missing_name_are_errors() {
		assert!(split_args(&words(&["--tree", "both"]), None).is_err());
		assert!(split_args(&words(&["--tree"]), None).is_err());
		assert!(split_args(&words(&["x"]), Some("sideways")).is_err());
	}

	#[test]
	fn the_workspace_folders() {
		assert_eq!(Tree::Old.workspace_dir(), ".");
		assert_eq!(Tree::New.workspace_dir(), "crates1");
	}
}
