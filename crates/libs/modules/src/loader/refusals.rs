//! Conflicts, standalone game modules and `only_with`, checked after the order is known (spec/mods/pzr-layout.md PM2.3, PM3.7).

use std::collections::{BTreeMap, BTreeSet, HashSet};

use super::settings::VanillaState;
use crate::manifest::{Manifest, VANILLA};

/// A module refused after the order, with the reason.
pub(super) struct Rejection {
	pub namespace: String,
	pub reason: String,
}

pub(super) struct RefusalView<'a> {
	pub modules: &'a BTreeMap<String, &'a Manifest>,
	pub vanilla: VanillaState,
	/// The modules whose files match the release hash list: `only_with` never counts them against a module.
	pub builtin: &'a HashSet<String>,
}

/// Goes through the modules in load order and gives the ones to refuse: the later one of two modules that conflict; a module that conflicts with
/// `vanilla` while the vanilla game runs; the later of two standalone game modules; then, from the modules that are left, the ones that fail their
/// `only_with`.
pub(super) fn find_rejections(view: &RefusalView<'_>, in_load_order: &[String]) -> Vec<Rejection> {
	let mut kept: Vec<&str> = Vec::new();
	let mut rejections = Vec::new();
	for namespace in in_load_order {
		match conflict_reason(view, &kept, namespace) {
			Some(reason) => rejections.push(Rejection {
				namespace: namespace.clone(),
				reason,
			}),
			None => kept.push(namespace),
		}
	}
	for namespace in &kept {
		if let Some(reason) = only_with_reason(view, &kept, namespace) {
			rejections.push(Rejection {
				namespace: (*namespace).to_owned(),
				reason,
			});
		}
	}
	rejections
}

fn conflict_reason(view: &RefusalView<'_>, earlier: &[&str], namespace: &str) -> Option<String> {
	let manifest = view.modules[namespace];
	if manifest.is_standalone_game() && view.vanilla == VanillaState::Game {
		return Some(
			"conflicts with the vanilla game, which is running: this module does not work inside vanilla; turn the vanilla game off"
				.to_owned(),
		);
	}
	if let Some(other) = earlier.iter().find(|other| {
		manifest.conflicts.iter().any(|c| c == **other)
			|| view.modules[**other]
				.conflicts
				.iter()
				.any(|c| c == namespace)
	}) {
		return Some(format!("conflicts with module \"{other}\""));
	}
	if manifest.is_standalone_game()
		&& let Some(other) = earlier
			.iter()
			.find(|o| view.modules[**o].is_standalone_game())
	{
		return Some(format!(
			"two standalone game modules cannot run together: \"{other}\" is already loaded"
		));
	}
	None
}

fn only_with_reason(view: &RefusalView<'_>, kept: &[&str], namespace: &str) -> Option<String> {
	let allowed = view.modules[namespace].only_with.as_ref()?;
	let needed = dependency_closure(view, namespace);
	let mut offenders: Vec<&str> = kept
		.iter()
		.copied()
		.filter(|other| *other != namespace)
		.filter(|other| !needed.contains(*other) && !view.builtin.contains(*other))
		.filter(|other| !allowed.iter().any(|a| a == other))
		.collect();
	if view.vanilla == VanillaState::Game && !allowed.iter().any(|a| a == VANILLA) {
		offenders.push(VANILLA);
	}
	if offenders.is_empty() {
		return None;
	}
	Some(format!(
		"only_with: not on its list: {}",
		offenders.join(", ")
	))
}

/// The modules a module needs, directly or through others.
fn dependency_closure(view: &RefusalView<'_>, namespace: &str) -> BTreeSet<String> {
	let mut found = BTreeSet::new();
	let mut pending = vec![namespace.to_owned()];
	while let Some(next) = pending.pop() {
		let Some(manifest) = view.modules.get(&next) else {
			continue;
		};
		for dependency in &manifest.dependencies {
			if found.insert(dependency.namespace.clone()) {
				pending.push(dependency.namespace.clone());
			}
		}
	}
	found
}
