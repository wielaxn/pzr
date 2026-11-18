//! Which modules can run: dependencies, versions, the vanilla game and cycles (spec/mods/pzr-layout.md PM2.3, PM2.4).

use std::collections::{BTreeMap, BTreeSet};

use semver::{Version, VersionReq};

use super::settings::VanillaState;
use crate::manifest::{Dependency, Manifest, Mount, VANILLA};

/// The modules of one session the check looks at, with the facts about the vanilla game.
pub(super) struct DependencyView<'a> {
	pub modules: &'a BTreeMap<String, &'a Manifest>,
	/// What the vanilla shim mounts; `Off` when there is no usable shim.
	pub vanilla: VanillaState,
	pub game_version: Option<&'a str>,
}

/// One module that cannot run, with the log line.
pub(super) struct Unavailable {
	pub namespace: String,
	pub reason: String,
	/// The log line: names the listed module and what it needs.
	pub line: String,
}

/// Finds the modules of `active` that cannot run. A cycle makes every member unavailable; a missing dependency makes the dependent unavailable
/// and so, in turn, the modules that need it.
pub(super) fn find_unavailable(
	view: &DependencyView<'_>,
	active: &BTreeSet<String>,
) -> Vec<Unavailable> {
	let mut unavailable: BTreeMap<String, String> = BTreeMap::new();
	for cycle in cycles(view, active) {
		let text = format!(
			"in a dependency cycle: {} -> {}",
			cycle.join(" -> "),
			cycle[0]
		);
		for member in cycle {
			unavailable.insert(member, text.clone());
		}
	}
	loop {
		let mut changed = false;
		let pending: Vec<&String> = active
			.iter()
			.filter(|n| !unavailable.contains_key(*n))
			.collect();
		for namespace in pending {
			let manifest = view.modules[namespace];
			let missing = manifest
				.dependencies
				.iter()
				.find_map(|dependency| unmet(view, active, &unavailable, dependency));
			if let Some(reason) = missing {
				unavailable.insert(namespace.clone(), reason);
				changed = true;
			}
		}
		if !changed {
			break;
		}
	}
	unavailable
		.into_iter()
		.map(|(namespace, reason)| Unavailable {
			line: format!("module \"{namespace}\" is unavailable: {reason}"),
			namespace,
			reason,
		})
		.collect()
}

/// Why a dependency is not met, or `None` when it is.
fn unmet(
	view: &DependencyView<'_>,
	active: &BTreeSet<String>,
	unavailable: &BTreeMap<String, String>,
	dependency: &Dependency,
) -> Option<String> {
	if dependency.namespace == VANILLA {
		return unmet_vanilla(view, dependency);
	}
	let name = &dependency.namespace;
	if !active.contains(name) || unavailable.contains_key(name) {
		return Some(format!(
			"needs module \"{name}\", which is not enabled or not available"
		));
	}
	let version = &view.modules[name].version;
	if !dependency.requirement.matches(version) {
		return Some(format!(
			"needs module \"{name}\" {}, found {version}",
			dependency.requirement
		));
	}
	None
}

fn unmet_vanilla(view: &DependencyView<'_>, dependency: &Dependency) -> Option<String> {
	let mounted = match dependency.mount {
		Mount::Game => view.vanilla == VanillaState::Game,
		Mount::Data => view.vanilla != VanillaState::Off,
	};
	if !mounted {
		return Some(match dependency.mount {
			Mount::Game => "needs the vanilla game".to_owned(),
			Mount::Data => "needs the game's data".to_owned(),
		});
	}
	if !version_fits(&dependency.requirement, view.game_version) {
		let found = view.game_version.unwrap_or("unknown");
		return Some(format!(
			"needs the vanilla game {}, found {found}",
			dependency.requirement
		));
	}
	None
}

/// Matches the game's version text against a requirement: an unknown version fails a numeric requirement and passes `*`.
pub fn version_fits(requirement: &VersionReq, game_version: Option<&str>) -> bool {
	if *requirement == VersionReq::STAR {
		return true;
	}
	game_version
		.and_then(game_version_as_semver)
		.is_some_and(|version| requirement.matches(&version))
}

/// `42.22` is read as `42.22.0`; text that is not numbers and dots is not a version.
fn game_version_as_semver(text: &str) -> Option<Version> {
	let mut numbers = text
		.split('.')
		.map(|part| part.parse::<u64>().ok())
		.collect::<Option<Vec<_>>>()?;
	numbers.resize(3.max(numbers.len()), 0);
	Some(Version::new(numbers[0], numbers[1], numbers[2]))
}

/// The cycles among the modules of `active`, each as the list of its members in dependency order (Tarjan's strongly connected components).
fn cycles(view: &DependencyView<'_>, active: &BTreeSet<String>) -> Vec<Vec<String>> {
	let mut search = CycleSearch {
		view,
		active,
		index: BTreeMap::new(),
		low: BTreeMap::new(),
		stack: Vec::new(),
		on_stack: BTreeSet::new(),
		counter: 0,
		found: Vec::new(),
	};
	for namespace in active {
		if !search.index.contains_key(namespace) {
			search.visit(namespace);
		}
	}
	search.found
}

struct CycleSearch<'a> {
	view: &'a DependencyView<'a>,
	active: &'a BTreeSet<String>,
	index: BTreeMap<String, usize>,
	low: BTreeMap<String, usize>,
	stack: Vec<String>,
	on_stack: BTreeSet<String>,
	counter: usize,
	found: Vec<Vec<String>>,
}

impl CycleSearch<'_> {
	fn visit(&mut self, namespace: &str) {
		self.index.insert(namespace.to_owned(), self.counter);
		self.low.insert(namespace.to_owned(), self.counter);
		self.counter += 1;
		self.stack.push(namespace.to_owned());
		self.on_stack.insert(namespace.to_owned());
		let needs: Vec<String> = self.view.modules[namespace]
			.dependencies
			.iter()
			.map(|d| d.namespace.clone())
			.filter(|n| self.active.contains(n))
			.collect();
		for next in needs {
			if !self.index.contains_key(&next) {
				self.visit(&next);
				let lowered = self.low[namespace].min(self.low[&next]);
				self.low.insert(namespace.to_owned(), lowered);
			} else if self.on_stack.contains(&next) {
				let lowered = self.low[namespace].min(self.index[&next]);
				self.low.insert(namespace.to_owned(), lowered);
			}
		}
		if self.low[namespace] == self.index[namespace] {
			self.close_component(namespace);
		}
	}

	fn close_component(&mut self, root: &str) {
		let mut members = Vec::new();
		while let Some(top) = self.stack.pop() {
			self.on_stack.remove(&top);
			let done = top == root;
			members.push(top);
			if done {
				break;
			}
		}
		if members.len() > 1 {
			members.reverse();
			self.found.push(members);
		}
	}
}
