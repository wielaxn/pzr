//! The Lua file lists of a session per role: the files of the vanilla game, the modules and the workshop mods in load order, one run per path
//! (spec/mods/pzr-layout.md PM2.7, PM5.9). The rule is the workshop mods' (`pz_content::mods::lua_order::merge_providers`), not a copy.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

use pz_content::mods::lua_order::merge_providers;

use super::session::Session;
use crate::manifest::{Manifest, NodeName, VANILLA};
use crate::role::{Role, SessionKind};

/// One Lua file that runs, or waits for a `require`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LuaEntry {
	pub role: Role,
	/// The lower-cased path below the role's folder: what `require` names (with `.lua`) and what one run per path compares.
	pub key: String,
	/// The file to read.
	pub file: PathBuf,
	/// The chunk name: `pzr/<namespace>/<path inside the module without the leading lua/>` for a module's file.
	pub chunk: String,
	/// Whose file it is.
	pub owner: NodeName,
	/// True when the file runs only when first `require`d.
	pub on_demand: bool,
}

/// The files of the vanilla game and of the workshop mods, which the shim lists in the rules of the mod loader; the module loader merges them
/// with the modules' files at their places in the load order. Keyed by the node.
pub type ExternalLua = BTreeMap<NodeName, Vec<LuaEntry>>;

/// The Lua of a session: per pass the files that run in order, and the files that wait.
#[derive(Clone, Debug)]
pub struct LuaLists {
	pub passes: Vec<(Role, Vec<LuaEntry>)>,
	pub demand: DemandSet,
	/// Log lines: a shadow that was not applied.
	pub lines: Vec<String>,
}

impl LuaLists {
	/// The files of one pass.
	pub fn pass(&self, role: Role) -> &[LuaEntry] {
		self.passes
			.iter()
			.find(|(r, _)| *r == role)
			.map_or(&[], |(_, files)| files.as_slice())
	}
}

/// The files that run when first `require`d. Each runs once.
#[derive(Clone, Debug, Default)]
pub struct DemandSet {
	waiting: Vec<LuaEntry>,
	ran: HashSet<(Role, String)>,
}

impl DemandSet {
	/// `require(name)`: the file to run, the first time only. The name is a path below a role folder, with or without `.lua`.
	pub fn require(&mut self, name: &str) -> Option<LuaEntry> {
		let key = require_key(name);
		let entry = self
			.waiting
			.iter()
			.find(|e| e.key == key && !self.ran.contains(&(e.role, e.key.clone())))?
			.clone();
		self.ran.insert((entry.role, entry.key.clone()));
		Some(entry)
	}

	/// True while a file is waiting for this name.
	pub fn waits_for(&self, name: &str) -> bool {
		let key = require_key(name);
		self.waiting
			.iter()
			.any(|e| e.key == key && !self.ran.contains(&(e.role, e.key.clone())))
	}
}

fn require_key(name: &str) -> String {
	let lowered = name.replace('\\', "/").to_ascii_lowercase();
	if lowered.ends_with(".lua") {
		lowered
	} else {
		format!("{lowered}.lua")
	}
}

/// The chunk name of a module's file.
pub fn module_chunk_name(namespace: &str, file: &str) -> String {
	let inside = file.strip_prefix("lua/").unwrap_or(file);
	format!("pzr/{namespace}/{inside}")
}

impl Session {
	/// The Lua lists for a session of this kind. `external` holds the shim's lists for `vanilla` and the workshop mods.
	pub fn lua_lists(&self, kind: SessionKind, external: &ExternalLua) -> LuaLists {
		let mut passes = Vec::new();
		let mut waiting = Vec::new();
		let mut lines = Vec::new();
		for role in kind.passes() {
			let mut holders: HashMap<String, String> = HashMap::new();
			let providers: Vec<_> = self
				.order()
				.iter()
				.map(|node| {
					let files = self.provider_files(node, role, external, &holders, &mut lines);
					for (key, _) in &files {
						holders.insert(key.clone(), holder_name(node));
					}
					files
				})
				.collect();
			let (on_demand, runs): (Vec<_>, Vec<_>) = merge_providers(providers)
				.into_iter()
				.map(|(_, entry)| entry)
				.partition(|entry| entry.on_demand);
			passes.push((role, runs));
			waiting.extend(on_demand);
		}
		LuaLists {
			passes,
			demand: DemandSet {
				waiting,
				ran: HashSet::new(),
			},
			lines,
		}
	}

	fn provider_files(
		&self,
		node: &NodeName,
		role: Role,
		external: &ExternalLua,
		holders: &HashMap<String, String>,
		lines: &mut Vec<String>,
	) -> Vec<(String, LuaEntry)> {
		match node {
			NodeName::Module(namespace) => self.module_files(namespace, role, holders, lines),
			other => external
				.get(other)
				.into_iter()
				.flatten()
				.filter(|entry| entry.role == role)
				.map(|entry| (entry.key.clone(), entry.clone()))
				.collect(),
		}
	}

	/// A module's files of one role. A file at a path an earlier provider already holds replaces it only when the module's manifest says so
	/// (`[overrides]`, spec PM3.5); without the declaration the earlier file stays and one line names both.
	fn module_files(
		&self,
		namespace: &str,
		role: Role,
		holders: &HashMap<String, String>,
		lines: &mut Vec<String>,
	) -> Vec<(String, LuaEntry)> {
		let (Some(module), Some(entry)) = (self.module(namespace), self.entry(namespace)) else {
			return Vec::new();
		};
		let mut files = Vec::new();
		for planned in module
			.lua
			.run_list(role)
			.chain(module.lua.demand_list(role))
		{
			if let Some(holder) = holders.get(&planned.key)
				&& holder != namespace
				&& !declares_override(&module.manifest, holder, &planned.file)
			{
				lines.push(format!(
					"module \"{namespace}\" provides {} that \"{holder}\" already provides; the earlier file stays (no [overrides] entry)",
					planned.file
				));
				continue;
			}
			let lua_entry = LuaEntry {
				role,
				key: planned.key.clone(),
				file: entry.folder.join(&planned.file),
				chunk: module_chunk_name(namespace, &planned.file),
				owner: NodeName::Module(namespace.to_owned()),
				on_demand: planned.on_demand,
			};
			files.push((planned.key.clone(), lua_entry));
		}
		files
	}
}

/// The name a provider is known by in `[overrides]`: a module's namespace; the vanilla game and its workshop mods are `vanilla`.
fn holder_name(node: &NodeName) -> String {
	match node {
		NodeName::Module(namespace) => namespace.clone(),
		NodeName::Vanilla | NodeName::Mod(_) => VANILLA.to_owned(),
	}
}

fn declares_override(manifest: &Manifest, holder: &str, file: &str) -> bool {
	manifest
		.overrides
		.get(holder)
		.is_some_and(|paths| paths.iter().any(|p| p.eq_ignore_ascii_case(file)))
}
