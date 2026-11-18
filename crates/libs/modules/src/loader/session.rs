//! One session's module list: which modules load, in which order, and which game is played (spec/mods/pzr-layout.md PM4.1, section 3).

use std::collections::{BTreeMap, BTreeSet};

use super::dependencies::{DependencyView, find_unavailable};
use super::discovery::{Discovery, Module};
use super::ordering::{OrderView, compute_order};
use super::refusals::{RefusalView, find_rejections};
use super::settings::VanillaState;
use super::state::{Game, ModuleEntry, ModuleState, SessionInputs};
use crate::manifest::{Kind, LoadWhen, Manifest, NodeName, VANILLA};
use crate::refusal::{Refusal, RefusalKind};

/// The result of building a session.
#[derive(Clone, Debug)]
pub struct Session {
	entries: Vec<ModuleEntry>,
	order: Vec<NodeName>,
	game: Game,
	lines: Vec<String>,
	modules: BTreeMap<String, Module>,
	vanilla: VanillaState,
}

impl Session {
	/// Every discovered module with what became of it, by namespace.
	pub fn entries(&self) -> &[ModuleEntry] {
		&self.entries
	}

	/// The load order: the vanilla game, the modules and the workshop mods.
	pub fn order(&self) -> &[NodeName] {
		&self.order
	}

	pub fn game(&self) -> &Game {
		&self.game
	}

	/// What the vanilla shim mounts in this session (`Off` when there is no usable shim).
	pub fn vanilla_state(&self) -> VanillaState {
		self.vanilla
	}

	/// The log lines of the build: the order, the refusals, the dropped soft edges.
	pub fn lines(&self) -> &[String] {
		&self.lines
	}

	/// A loaded module.
	pub fn module(&self, namespace: &str) -> Option<&Module> {
		self.modules.get(namespace)
	}

	/// The loaded modules in load order.
	pub fn loaded_in_order(&self) -> impl Iterator<Item = (&str, &Module)> {
		self.order.iter().filter_map(|node| match node {
			NodeName::Module(namespace) => self
				.modules
				.get(namespace)
				.map(|module| (namespace.as_str(), module)),
			_ => None,
		})
	}

	pub fn entry(&self, namespace: &str) -> Option<&ModuleEntry> {
		self.entries.iter().find(|e| e.namespace == namespace)
	}

	/// Builds the session: validates, enables, checks dependencies, orders, applies conflicts and `only_with`, picks the game.
	// pzr:ext D1380 the session picks modules by dependencies, conflicts and load times and plays a standalone game module when vanilla is off
	pub fn build(discovery: &Discovery, inputs: &SessionInputs) -> Session {
		let mut builder = Builder::new(discovery, inputs);
		builder.run();
		builder.finish()
	}
}

struct Builder<'a> {
	discovery: &'a Discovery,
	inputs: &'a SessionInputs,
	/// The modules with a valid manifest, the vanilla shim apart.
	modules: BTreeMap<String, &'a Module>,
	vanilla: VanillaState,
	states: BTreeMap<String, ModuleState>,
	rejected: BTreeMap<String, String>,
	order: Vec<NodeName>,
	lines: Vec<String>,
}

impl<'a> Builder<'a> {
	fn new(discovery: &'a Discovery, inputs: &'a SessionInputs) -> Builder<'a> {
		let modules: BTreeMap<String, &Module> = discovery
			.found
			.iter()
			.filter_map(|d| d.module.as_ref().ok().map(|m| (d.namespace.clone(), m)))
			.filter(|(_, module)| module.manifest.kind != Some(Kind::VanillaShim))
			.filter(|(namespace, _)| !inputs.damaged.contains_key(namespace))
			.collect();
		let shim_usable = discovery
			.get(VANILLA)
			.and_then(|d| d.module.as_ref().ok())
			.is_some_and(|m| m.manifest.kind == Some(Kind::VanillaShim));
		Builder {
			discovery,
			inputs,
			modules,
			vanilla: if shim_usable {
				inputs.settings.vanilla_state
			} else {
				VanillaState::Off
			},
			states: BTreeMap::new(),
			rejected: BTreeMap::new(),
			order: Vec::new(),
			lines: discovery
				.ignored
				.iter()
				.map(|l| format!("ignored: {l}"))
				.collect(),
		}
	}

	fn manifests(&self) -> BTreeMap<String, &'a Manifest> {
		self.modules
			.iter()
			.map(|(namespace, module)| (namespace.clone(), &module.manifest))
			.collect()
	}

	fn run(&mut self) {
		loop {
			self.settle_states();
			self.compute_order();
			if !self.reject_conflicts() {
				break;
			}
		}
		self.lines.push(format!(
			"load order: {}",
			self.order
				.iter()
				.map(NodeName::written)
				.collect::<Vec<_>>()
				.join(", ")
		));
	}

	/// The module a player's or a built-in's choice leaves on, before dependencies and conflicts.
	fn is_enabled(&self, namespace: &str) -> bool {
		let settings = &self.inputs.settings;
		if settings.disabled.iter().any(|n| n == namespace) {
			return false;
		}
		self.inputs.builtin.contains(namespace) || settings.enabled.iter().any(|n| n == namespace)
	}

	/// The reason an enabled module is not wanted in this session, from its load time.
	fn gate(&self, manifest: &Manifest) -> Option<&'static str> {
		match manifest.load_when {
			LoadWhen::Always | LoadWhen::Demand => None,
			LoadWhen::Debug => (!self.inputs.debug).then_some("loads only in debug mode"),
			LoadWhen::Fallback => {
				(!self.inputs.fallback).then_some("loads only when the fallback menu is shown")
			}
		}
	}

	/// Decides every module's state from the enabled choice, the load times, the dependencies and the modules refused so far.
	fn settle_states(&mut self) {
		let manifests = self.manifests();
		let mut states = BTreeMap::new();
		let mut candidates = BTreeSet::new();
		let mut demand_candidates = BTreeSet::new();
		for (namespace, manifest) in &manifests {
			if let Some(reason) = self.rejected.get(namespace) {
				states.insert(namespace.clone(), ModuleState::Rejected(reason.clone()));
			} else if !self.is_enabled(namespace) {
				states.insert(namespace.clone(), ModuleState::Disabled);
			} else if let Some(reason) = self.gate(manifest) {
				states.insert(namespace.clone(), ModuleState::NotNeeded(reason.to_owned()));
			} else if manifest.load_when == LoadWhen::Demand {
				demand_candidates.insert(namespace.clone());
			} else {
				candidates.insert(namespace.clone());
			}
		}
		let view = DependencyView {
			modules: &manifests,
			vanilla: self.vanilla,
			game_version: self.inputs.game_version.as_deref(),
		};
		let demanded = self.demanded_modules(&view, &candidates, &demand_candidates);
		let active: BTreeSet<String> = candidates.union(&demanded).cloned().collect();
		let unavailable = find_unavailable(&view, &active);
		for module in &unavailable {
			self.lines.push(module.line.clone());
			states.insert(
				module.namespace.clone(),
				ModuleState::Unavailable(module.reason.clone()),
			);
		}
		for namespace in candidates.union(&demanded) {
			states
				.entry(namespace.clone())
				.or_insert(ModuleState::Loaded);
		}
		for namespace in demand_candidates.difference(&demanded) {
			states.insert(
				namespace.clone(),
				ModuleState::NotNeeded("loads only when something needs it".to_owned()),
			);
		}
		self.states = states;
	}

	/// The `demand` modules that something running needs: the dependencies of the modules that can run, the engine's own demands, and what those
	/// need in turn. A module that cannot run because of something else brings nothing in.
	fn demanded_modules(
		&self,
		view: &DependencyView<'_>,
		candidates: &BTreeSet<String>,
		demand_candidates: &BTreeSet<String>,
	) -> BTreeSet<String> {
		let trial: BTreeSet<String> = candidates.union(demand_candidates).cloned().collect();
		let broken: BTreeSet<String> = find_unavailable(view, &trial)
			.into_iter()
			.map(|u| u.namespace)
			.collect();
		let wants = |namespace: &String| -> Vec<String> {
			view.modules[namespace]
				.dependencies
				.iter()
				.map(|d| d.namespace.clone())
				.filter(|n| demand_candidates.contains(n))
				.collect()
		};
		let mut needed: BTreeSet<String> = BTreeSet::new();
		let mut pending: Vec<String> = candidates
			.iter()
			.filter(|n| !broken.contains(*n))
			.flat_map(wants)
			.chain(
				self.inputs
					.engine_demands
					.iter()
					.filter(|n| demand_candidates.contains(*n))
					.cloned(),
			)
			.collect();
		while let Some(next) = pending.pop() {
			if !broken.contains(&next) && needed.insert(next.clone()) {
				pending.extend(wants(&next));
			}
		}
		needed
	}

	fn live(&self) -> Vec<String> {
		self.states
			.iter()
			.filter(|(_, state)| **state == ModuleState::Loaded)
			.map(|(namespace, _)| namespace.clone())
			.collect()
	}

	fn compute_order(&mut self) {
		let manifests = self.manifests();
		let live: BTreeMap<String, &Manifest> = self
			.live()
			.into_iter()
			.map(|namespace| {
				let manifest = manifests[&namespace];
				(namespace, manifest)
			})
			.collect();
		let workshop: &[_] = if self.vanilla == VanillaState::Game {
			&self.inputs.workshop_mods
		} else {
			&[]
		};
		let view = OrderView {
			modules: &live,
			vanilla_present: self.vanilla != VanillaState::Off,
			workshop,
			builtin: &self.inputs.builtin,
			player_order: &self.inputs.settings.enabled,
		};
		let (order, dropped) = compute_order(&view);
		self.lines.extend(dropped.iter().map(|d| d.line()));
		self.order = order;
	}

	/// Refuses what conflicts or fails `only_with`; true when something was refused (the dependents must be looked at again).
	fn reject_conflicts(&mut self) -> bool {
		let manifests = self.manifests();
		let live: BTreeMap<String, &Manifest> = self
			.live()
			.into_iter()
			.map(|namespace| {
				let manifest = manifests[&namespace];
				(namespace, manifest)
			})
			.collect();
		let in_order: Vec<String> = self
			.order
			.iter()
			.filter_map(|node| match node {
				NodeName::Module(namespace) => Some(namespace.clone()),
				_ => None,
			})
			.collect();
		let view = RefusalView {
			modules: &live,
			vanilla: self.vanilla,
			builtin: &self.inputs.builtin,
		};
		let rejections = find_rejections(&view, &in_order);
		for rejection in &rejections {
			self.lines.push(format!(
				"module \"{}\" is refused: {}",
				rejection.namespace, rejection.reason
			));
			self.rejected
				.insert(rejection.namespace.clone(), rejection.reason.clone());
		}
		!rejections.is_empty()
	}

	fn finish(self) -> Session {
		let game = self.choose_game();
		let entries = self.entries();
		let loaded: BTreeMap<String, Module> = self
			.modules
			.iter()
			.filter(|(namespace, _)| self.states.get(*namespace) == Some(&ModuleState::Loaded))
			.map(|(namespace, module)| (namespace.clone(), (*module).clone()))
			.collect();
		let mut seen = std::collections::HashSet::new();
		let mut lines: Vec<String> = self
			.lines
			.into_iter()
			.filter(|l| seen.insert(l.clone()))
			.collect();
		if game == Game::None {
			lines.push("no game: no vanilla game and no standalone game module".to_owned());
		}
		Session {
			entries,
			order: self.order,
			game,
			lines,
			modules: loaded,
			vanilla: self.vanilla,
		}
	}

	fn entries(&self) -> Vec<ModuleEntry> {
		self.discovery
			.found
			.iter()
			.map(|found| {
				let damaged = self.inputs.damaged.get(&found.namespace);
				let (state, name, version, warnings) = match (&found.module, damaged) {
					(Err(refusal), _) => (
						ModuleState::Refused(refusal.clone()),
						None,
						None,
						Vec::new(),
					),
					(Ok(module), Some(files)) => (
						ModuleState::Refused(Refusal::new(
							RefusalKind::Unreadable,
							format!("files of the release are missing: {}", files.join(", ")),
						)),
						Some(module.manifest.name.clone()),
						Some(module.manifest.version.to_string()),
						Vec::new(),
					),
					(Ok(module), None) => (
						self.state_of(&found.namespace, module),
						Some(module.manifest.name.clone()),
						Some(module.manifest.version.to_string()),
						module.warnings.clone(),
					),
				};
				ModuleEntry {
					namespace: found.namespace.clone(),
					folder: found.folder.clone(),
					state,
					name,
					version,
					warnings,
					builtin: self.inputs.builtin.contains(&found.namespace),
					changed_since_release: self
						.inputs
						.changed_since_release
						.contains(&found.namespace),
				}
			})
			.collect()
	}

	fn state_of(&self, namespace: &str, module: &Module) -> ModuleState {
		if module.manifest.kind == Some(Kind::VanillaShim) {
			return match self.vanilla {
				VanillaState::Off => ModuleState::Disabled,
				_ => ModuleState::Loaded,
			};
		}
		self.states
			.get(namespace)
			.cloned()
			.unwrap_or(ModuleState::Disabled)
	}

	/// The game of the session (spec PM3.3): the vanilla game when it runs, else the one standalone game module, else none. A game asked for by
	/// name wins when it can be the game.
	fn choose_game(&self) -> Game {
		let loaded_standalone: Vec<&String> = self
			.modules
			.iter()
			.filter(|(namespace, module)| {
				module.manifest.is_standalone_game()
					&& self.states.get(*namespace) == Some(&ModuleState::Loaded)
			})
			.map(|(namespace, _)| namespace)
			.collect();
		let vanilla_game = self.vanilla == VanillaState::Game;
		let asked = self
			.inputs
			.game_choice
			.as_deref()
			.or(self.inputs.settings.game.as_deref());
		match asked {
			Some(VANILLA) if vanilla_game => return Game::Vanilla,
			Some(name) if loaded_standalone.iter().any(|n| n.as_str() == name) => {
				return Game::Module(name.to_owned());
			}
			_ => {}
		}
		if vanilla_game {
			Game::Vanilla
		} else {
			match loaded_standalone.first() {
				Some(namespace) => Game::Module((*namespace).clone()),
				None => Game::None,
			}
		}
	}
}
