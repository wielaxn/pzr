//! Allowed workspace dependencies per crate of the new tree (`crates1/`), the counterpart of `allowed.rs`. A crate may also depend
//! by path on the shared crates of the old tree (the libraries of group A, docs/design/ecs.md 12.3a); those are named in its row.
//! Edit this table and the new tree's section of docs/design/architecture.md (when it exists) together.

/// Each entry is a crate of the new tree and the crates it may depend on.
pub const ALLOWED: &[(&str, &[&str])] = &[
	// The placeholder that proves the path dependency on a shared crate of the old tree; removed with the first real crate.
	("pz-tree-check", &["pz-core"]),
];
