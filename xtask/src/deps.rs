//! The dependency-rule check: workspace crates may depend only on what the allowed table lists.

use std::collections::{BTreeMap, BTreeSet};

/// A workspace crate and the workspace crates it depends on (normal, dev and build).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
	pub name: String,
	pub deps: BTreeSet<String>,
}

/// Which dependencies count as edges of the graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edges {
	/// Only dependencies on other members of the workspace.
	Members,
	/// Also dependencies by path on crates outside the workspace: the new tree's shared crates of the old tree.
	MembersAndPathDependencies,
}

/// Reads `cargo metadata --no-deps` output into workspace packages.
pub fn parse_metadata(json: &str, edges: Edges) -> Result<Vec<Package>, String> {
	let value: serde_json::Value =
		serde_json::from_str(json).map_err(|e| format!("invalid cargo metadata: {e}"))?;
	let packages = value["packages"]
		.as_array()
		.ok_or("cargo metadata has no `packages` array")?;
	let names: BTreeSet<&str> = packages.iter().filter_map(|p| p["name"].as_str()).collect();
	let mut out = Vec::new();
	for p in packages {
		let name = p["name"].as_str().ok_or("package without a name")?;
		let deps = p["dependencies"]
			.as_array()
			.map(|a| {
				a.iter()
					.filter(|d| {
						let by_path =
							edges == Edges::MembersAndPathDependencies && d["path"].is_string();
						by_path || d["name"].as_str().is_some_and(|n| names.contains(n))
					})
					.filter_map(|d| d["name"].as_str())
					.collect::<Vec<_>>()
			})
			.unwrap_or_default()
			.into_iter()
			.map(str::to_owned)
			.collect();
		out.push(Package {
			name: name.to_owned(),
			deps,
		});
	}
	Ok(out)
}

/// Returns every violation of the allowed table; empty means the graph is fine.
pub fn check(packages: &[Package], allowed: &[(&str, &[&str])]) -> Vec<String> {
	let table: BTreeMap<&str, &[&str]> = allowed.iter().copied().collect();
	let mut violations = Vec::new();

	for p in packages {
		match table.get(p.name.as_str()) {
			None => violations.push(format!("crate `{}` is not in the allowed table", p.name)),
			Some(ok) => {
				for d in &p.deps {
					if !ok.contains(&d.as_str()) {
						violations.push(format!(
							"`{}` depends on `{d}`, which its row does not allow (allowed: {})",
							p.name,
							if ok.is_empty() {
								"nothing".to_owned()
							} else {
								ok.join(", ")
							}
						));
					}
				}
			}
		}
	}
	let present: BTreeSet<&str> = packages.iter().map(|p| p.name.as_str()).collect();
	for name in table.keys() {
		if !present.contains(name) {
			violations.push(format!(
				"table entry `{name}` has no crate in the workspace"
			));
		}
	}
	violations.extend(find_cycles(packages));
	violations
}

/// Finds dependency cycles; each is reported once as `a -> b -> a`.
fn find_cycles(packages: &[Package]) -> Vec<String> {
	let graph: BTreeMap<&str, &BTreeSet<String>> = packages
		.iter()
		.map(|p| (p.name.as_str(), &p.deps))
		.collect();
	let mut done = BTreeSet::new();
	let mut found = Vec::new();
	for start in graph.keys() {
		let mut stack = Vec::new();
		visit(start, &graph, &mut stack, &mut done, &mut found);
	}
	found
}

fn visit<'a>(
	node: &'a str,
	graph: &BTreeMap<&'a str, &'a BTreeSet<String>>,
	stack: &mut Vec<&'a str>,
	done: &mut BTreeSet<&'a str>,
	found: &mut Vec<String>,
) {
	if let Some(at) = stack.iter().position(|&n| n == node) {
		let mut cycle = stack[at..].to_vec();
		cycle.push(node);
		found.push(format!("dependency cycle: {}", cycle.join(" -> ")));
		return;
	}
	if !done.insert(node) {
		return;
	}
	stack.push(node);
	if let Some(deps) = graph.get(node) {
		for d in deps.iter() {
			if let Some((&key, _)) = graph.get_key_value(d.as_str()) {
				visit(key, graph, stack, done, found);
			}
		}
	}
	stack.pop();
}

#[cfg(test)]
mod tests {
	use super::*;

	fn pkg(name: &str, deps: &[&str]) -> Package {
		Package {
			name: name.into(),
			deps: deps.iter().map(|d| d.to_string()).collect(),
		}
	}

	const TABLE: &[(&str, &[&str])] = &[("a", &[]), ("b", &["a"]), ("c", &["a", "b"])];

	#[test]
	fn accepts_graph_within_table() {
		let g = [pkg("a", &[]), pkg("b", &["a"]), pkg("c", &["b"])];
		assert!(check(&g, TABLE).is_empty());
	}

	#[test]
	fn rejects_forbidden_edge() {
		let g = [pkg("a", &["c"]), pkg("b", &["a"]), pkg("c", &[])];
		let v = check(&g, TABLE);
		assert!(v.iter().any(|m| m.contains("`a` depends on `c`")), "{v:?}");
	}

	#[test]
	fn rejects_unlisted_crate_and_missing_crate() {
		let g = [pkg("a", &[]), pkg("b", &["a"]), pkg("extra", &[])];
		let v = check(&g, TABLE);
		assert!(
			v.iter()
				.any(|m| m.contains("`extra` is not in the allowed table")),
			"{v:?}"
		);
		assert!(
			v.iter().any(|m| m.contains("table entry `c` has no crate")),
			"{v:?}"
		);
	}

	#[test]
	fn reports_cycle() {
		let table: &[(&str, &[&str])] = &[("a", &["b"]), ("b", &["a"])];
		let g = [pkg("a", &["b"]), pkg("b", &["a"])];
		let v = check(&g, table);
		assert_eq!(v, vec!["dependency cycle: a -> b -> a".to_owned()]);
	}

	#[test]
	fn parses_metadata_keeping_only_workspace_edges() {
		let json = r#"{"packages":[
            {"name":"a","dependencies":[{"name":"serde_json"}]},
            {"name":"b","dependencies":[{"name":"a"},{"name":"serde_json"}]}]}"#;
		let pkgs = parse_metadata(json, Edges::Members).unwrap();
		assert_eq!(pkgs, vec![pkg("a", &[]), pkg("b", &["a"])]);
	}

	#[test]
	fn the_new_tree_counts_path_dependencies_outside_the_workspace() {
		let json = r#"{"packages":[
            {"name":"pz-tree-check","dependencies":[
                {"name":"pz-core","path":"/repo/crates/core"},{"name":"sha2"}]}]}"#;
		let pkgs = parse_metadata(json, Edges::MembersAndPathDependencies).unwrap();
		assert_eq!(pkgs, vec![pkg("pz-tree-check", &["pz-core"])]);
		let members_only = parse_metadata(json, Edges::Members).unwrap();
		assert_eq!(members_only, vec![pkg("pz-tree-check", &[])]);
	}

	#[test]
	fn the_new_tree_table_allows_only_what_it_lists() {
		let g = [pkg("pz-tree-check", &["pz-core"])];
		assert!(check(&g, crate::allowed_new::ALLOWED).is_empty());
		let g = [pkg("pz-tree-check", &["pz-core", "pz-data"])];
		let v = check(&g, crate::allowed_new::ALLOWED);
		assert!(
			v.iter()
				.any(|m| m.contains("`pz-tree-check` depends on `pz-data`")),
			"{v:?}"
		);
	}

	#[test]
	fn vanilla_view_may_depend_only_on_shared_and_core() {
		let table: BTreeMap<_, _> = crate::allowed::ALLOWED.iter().copied().collect();
		assert_eq!(table["pz-render-vanilla"], ["pz-render-shared", "pz-core"]);
	}

	#[test]
	fn vanilla_view_may_not_depend_on_an_unlisted_crate() {
		let g = [
			pkg("pz-render-shared", &[]),
			pkg("pz-render-vanilla", &["pz-render-shared", "pz-world"]),
		];
		let v = check(&g, crate::allowed::ALLOWED);
		assert!(
			v.iter()
				.any(|m| m.contains("`pz-render-vanilla` depends on `pz-world`")),
			"{v:?}"
		);
	}

	#[test]
	fn vanilla_view_may_not_depend_on_enhanced_view() {
		let g = [
			pkg("pz-render-shared", &[]),
			pkg(
				"pz-render-vanilla",
				&["pz-render-shared", "pz-render-enhanced"],
			),
			pkg("pz-render-enhanced", &["pz-render-shared"]),
		];
		let v = check(&g, crate::allowed::ALLOWED);
		assert!(
			v.iter()
				.any(|m| m.contains("`pz-render-vanilla` depends on `pz-render-enhanced`")),
			"{v:?}"
		);
	}

	#[test]
	fn enhanced_view_may_depend_only_on_shared() {
		let table: BTreeMap<_, _> = crate::allowed::ALLOWED.iter().copied().collect();
		assert_eq!(table["pz-render-enhanced"], ["pz-render-shared"]);
	}

	#[test]
	fn client_may_depend_on_enhanced_view_as_optional_dependency() {
		let json = r#"{"packages":[
            {"name":"pz-render-enhanced","dependencies":[]},
            {"name":"pz-client","dependencies":[{"name":"pz-render-enhanced","optional":true}]}]}"#;
		let pkgs = parse_metadata(json, Edges::Members).unwrap();
		let table: BTreeMap<_, _> = crate::allowed::ALLOWED.iter().copied().collect();
		assert!(table["pz-client"].contains(&"pz-render-enhanced"));
		assert!(pkgs[1].deps.contains("pz-render-enhanced"));
	}
}
