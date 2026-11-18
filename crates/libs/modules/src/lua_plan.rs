//! Which Lua files of one module run, in which role and in which order, and what the manifest's patterns did (spec/mods/pzr-layout.md PM2.7).
//!
//! The default is the stock's layout: every `.lua` file below `lua/shared`, `lua/client` and `lua/server` of the module folder. The manifest's
//! `[lua]` table adds exceptions. The sort rule is the one of the workshop mods (`pz_content::mods::lua_order`), shared, not copied.

use std::collections::{HashMap, HashSet};

use pz_content::mods::lua_order::sort_by_load_order;

use crate::files::ModuleFiles;
use crate::glob::Glob;
use crate::manifest::{LuaLoad, LuaSection, Manifest, OrderEntry};
use crate::refusal::Warning;
use crate::role::Role;

/// One Lua file of a module, placed in a role.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedFile {
	pub role: Role,
	/// The lower-cased path below the role's folder (`theme.lua`, `util/text.lua`); for an `include` file, which has no role folder, the
	/// lower-cased path inside the module. Two files with one key in one role are one run (spec PM2.7: one run per path).
	pub key: String,
	/// The path inside the module folder, as the file is named on disk.
	pub file: String,
	/// True when the file runs only when first `require`d.
	pub on_demand: bool,
}

/// The Lua of one module: the files that run at the module's slot, per role in order, and the files that wait to be required.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LuaPlan {
	runs: Vec<PlannedFile>,
	on_demand: Vec<PlannedFile>,
}

impl LuaPlan {
	/// The files that run at the module's slot in this role, in order.
	pub fn run_list(&self, role: Role) -> impl Iterator<Item = &PlannedFile> {
		self.runs.iter().filter(move |file| file.role == role)
	}

	/// The files of this role that run when first `require`d.
	pub fn demand_list(&self, role: Role) -> impl Iterator<Item = &PlannedFile> {
		self.on_demand.iter().filter(move |file| file.role == role)
	}

	/// Every file the plan knows, run list first.
	pub fn all(&self) -> impl Iterator<Item = &PlannedFile> {
		self.runs.iter().chain(&self.on_demand)
	}
}

/// What planning gave: the plan and the warnings of the patterns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Planned {
	pub plan: LuaPlan,
	pub warnings: Vec<Warning>,
}

#[derive(Clone)]
struct Candidate {
	role: Role,
	key: String,
	file: String,
}

/// Plans the module's Lua from its manifest and its files.
// pzr:ext D1380 a module's Lua is found by folder and shaped by globbed exceptions in its manifest
pub fn plan_lua(manifest: &Manifest, files: &ModuleFiles) -> Planned {
	let lua = &manifest.lua;
	let candidates = candidates(lua, files);
	let mut warnings = pattern_warnings(lua, files, &candidates);
	let excluded = |file: &str| lua.exclude.iter().any(|glob| glob.matches(file));
	let runnable: Vec<Candidate> = candidates
		.into_iter()
		.filter(|candidate| !excluded(&candidate.file))
		.collect();
	let is_demand = |file: &str| {
		lua.load == LuaLoad::Demand || lua.demand.iter().any(|glob| glob.matches(file))
	};
	warnings.extend(ordered_and_on_demand(lua, &runnable, &is_demand));
	let (on_demand, immediate): (Vec<_>, Vec<_>) =
		runnable.into_iter().partition(|c| is_demand(&c.file));
	let runs = Role::ALL
		.into_iter()
		.flat_map(|role| ordered(&immediate, role, &lua.order))
		.map(|candidate| planned(candidate, false))
		.collect();
	let on_demand = on_demand.into_iter().map(|c| planned(c, true)).collect();
	Planned {
		plan: LuaPlan { runs, on_demand },
		warnings,
	}
}

fn planned(candidate: Candidate, on_demand: bool) -> PlannedFile {
	PlannedFile {
		role: candidate.role,
		key: candidate.key,
		file: candidate.file,
		on_demand,
	}
}

/// The files before `exclude`, `order` and `demand`: the root files of each role in the default order, then the `include` files.
fn candidates(lua: &LuaSection, files: &ModuleFiles) -> Vec<Candidate> {
	let mut candidates = Vec::new();
	for role in Role::ALL {
		let mut slot_of_key: HashMap<String, usize> = HashMap::new();
		let mut role_files: Vec<Candidate> = Vec::new();
		for root in &lua.roots {
			for candidate in root_files(root, role, files) {
				match slot_of_key.get(&candidate.key) {
					Some(&slot) => role_files[slot].file = candidate.file,
					None => {
						slot_of_key.insert(candidate.key.clone(), role_files.len());
						role_files.push(candidate);
					}
				}
			}
		}
		candidates.extend(role_files);
	}
	let known: HashSet<String> = candidates.iter().map(|c| c.file.clone()).collect();
	let mut included = included_files(lua, files, &known);
	candidates.append(&mut included);
	candidates
}

/// The files of one role below one root, in the default order.
fn root_files(root: &str, role: Role, files: &ModuleFiles) -> Vec<Candidate> {
	let prefix = format!("{}/{}/", root.trim_end_matches('/'), role.folder()).to_ascii_lowercase();
	let mut found: Vec<(String, Candidate)> = files
		.lua_paths()
		.filter(|path| path.to_ascii_lowercase().starts_with(&prefix))
		.map(|path| {
			let key = path[prefix.len()..].to_ascii_lowercase();
			let candidate = Candidate {
				role,
				key,
				file: path.to_owned(),
			};
			(path.to_ascii_lowercase(), candidate)
		})
		.collect();
	sort_by_load_order(&mut found);
	found.into_iter().map(|(_, candidate)| candidate).collect()
}

/// The `include` files: matched by the globs of a role, outside the files the roots already hold, each in the role of its key.
fn included_files(
	lua: &LuaSection,
	files: &ModuleFiles,
	known: &HashSet<String>,
) -> Vec<Candidate> {
	let mut included = Vec::new();
	let mut taken: HashSet<&str> = HashSet::new();
	for role in Role::ALL {
		let globs = lua.include.for_role(role);
		let mut matched: Vec<(String, Candidate)> = files
			.lua_paths()
			.filter(|path| !known.contains(*path) && globs.iter().any(|g| g.matches(path)))
			.filter(|path| taken.insert(*path))
			.map(|path| {
				let lowered = path.to_ascii_lowercase();
				let candidate = Candidate {
					role,
					key: lowered.clone(),
					file: path.to_owned(),
				};
				(lowered, candidate)
			})
			.collect();
		sort_by_load_order(&mut matched);
		included.extend(matched.into_iter().map(|(_, candidate)| candidate));
	}
	included
}

/// The files of one role ordered by `[lua] order` (spec PM2.7): the entries before the marker first, the marker's share in the default order,
/// the entries after the marker last; a file runs at its first matching entry.
fn ordered(files: &[Candidate], role: Role, order: &[OrderEntry]) -> Vec<Candidate> {
	let marker = order
		.iter()
		.position(|entry| matches!(entry, OrderEntry::Marker))
		.unwrap_or(order.len());
	let mut front: Vec<(usize, Candidate)> = Vec::new();
	let mut middle: Vec<Candidate> = Vec::new();
	let mut back: Vec<(usize, Candidate)> = Vec::new();
	for candidate in files.iter().filter(|c| c.role == role) {
		match first_entry(order, &candidate.file) {
			Some(entry) if entry < marker => front.push((entry, candidate.clone())),
			Some(entry) => back.push((entry, candidate.clone())),
			None => middle.push(candidate.clone()),
		}
	}
	// A stable sort keeps the default order inside one entry.
	front.sort_by_key(|(entry, _)| *entry);
	back.sort_by_key(|(entry, _)| *entry);
	front
		.into_iter()
		.chain(middle.into_iter().map(|c| (0, c)))
		.chain(back)
		.map(|(_, candidate)| candidate)
		.collect()
}

fn first_entry(order: &[OrderEntry], file: &str) -> Option<usize> {
	order.iter().position(|entry| match entry {
		OrderEntry::File(glob) => glob.matches(file),
		OrderEntry::Marker => false,
	})
}

/// Warning 1 (a pattern or a root that matches nothing) and warning 2 (a file both ordered and excluded).
fn pattern_warnings(
	lua: &LuaSection,
	files: &ModuleFiles,
	candidates: &[Candidate],
) -> Vec<Warning> {
	let mut warnings = Vec::new();
	if lua.roots_listed {
		for root in lua
			.roots
			.iter()
			.filter(|root| !files.has_folder(root.trim_end_matches('/')))
		{
			warnings.push(nothing("roots", root));
		}
	}
	let in_module = |glob: &Glob| files.lua_paths().any(|path| glob.matches(path));
	let in_candidates = |glob: &Glob| candidates.iter().any(|c| glob.matches(&c.file));
	for role in Role::ALL {
		for glob in lua.include.for_role(role).iter().filter(|g| !in_module(g)) {
			warnings.push(nothing("include", glob.source()));
		}
	}
	for glob in lua.exclude.iter().filter(|g| !in_module(g)) {
		warnings.push(nothing("exclude", glob.source()));
	}
	for glob in lua.demand.iter().filter(|g| !in_candidates(g)) {
		warnings.push(nothing("demand", glob.source()));
	}
	for entry in &lua.order {
		if let OrderEntry::File(glob) = entry
			&& !in_candidates(glob)
		{
			warnings.push(nothing("order", glob.source()));
		}
	}
	warnings.extend(ordered_and_excluded(lua, candidates));
	warnings
}

fn nothing(section: &'static str, pattern: &str) -> Warning {
	Warning::MatchesNothing {
		section,
		pattern: pattern.to_owned(),
	}
}

fn ordered_and_excluded(lua: &LuaSection, candidates: &[Candidate]) -> Vec<Warning> {
	candidates
		.iter()
		.filter(|c| first_entry(&lua.order, &c.file).is_some())
		.filter(|c| lua.exclude.iter().any(|glob| glob.matches(&c.file)))
		.map(|c| Warning::OrderedAndExcluded {
			file: c.file.clone(),
		})
		.collect()
}

fn ordered_and_on_demand(
	lua: &LuaSection,
	runnable: &[Candidate],
	is_demand: &dyn Fn(&str) -> bool,
) -> Vec<Warning> {
	runnable
		.iter()
		.filter(|c| first_entry(&lua.order, &c.file).is_some() && is_demand(&c.file))
		.map(|c| Warning::OrderedAndOnDemand {
			file: c.file.clone(),
		})
		.collect()
}
