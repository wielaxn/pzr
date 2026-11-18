//! The manifest of a module, `module.toml` (spec/mods/pzr-layout.md section 2): its types, and the reader that checks everything that needs only
//! the file itself. What needs the module's files (a pattern that matches nothing) is the validator's (`crate::validate`).

mod fields;
mod lua_section;
mod read;
mod references;
mod sections;

use std::collections::BTreeMap;

use semver::{Version, VersionReq};

use crate::glob::Glob;
use crate::role::Role;

pub use read::{Parsed, parse_manifest};
pub use references::{RESERVED_NAMESPACES, is_namespace};

/// The module API level this engine has: the surface of the `pzr.*` Lua functions and the manifest format (ours; a module asks for a level and
/// the engine refuses one above its own).
pub const CURRENT_API_LEVEL: u32 = 1;

/// The lowest module API level this engine still accepts (ours).
pub const LOWEST_API_LEVEL: u32 = 1;

/// The longest display name (spec PM2.2).
pub const MAX_NAME_CHARS: usize = 60;

/// The namespace of the shim of the vanilla game; only the shim may use it.
pub const VANILLA: &str = "vanilla";

/// What a module is.
#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
	/// The identity of the module, equal to its folder name.
	pub namespace: String,
	/// The display name.
	pub name: String,
	pub version: Version,
	/// The module API level the module was written for.
	pub api: u32,
	pub description: Option<String>,
	pub authors: Option<String>,
	pub url: Option<String>,
	pub licence: Option<String>,
	/// Modules the module needs (`[dependencies]`), `vanilla` included.
	pub dependencies: Vec<Dependency>,
	/// Modules named in `optional = [...]`: used when present, they only order.
	pub optional_dependencies: Vec<String>,
	/// The blacklist: namespaces, or `vanilla`, that cannot run together with this module.
	pub conflicts: Vec<String>,
	/// The discouraged whitelist; `None` when the module has none.
	pub only_with: Option<Vec<String>>,
	/// Soft order edges.
	pub order: OrderEdges,
	pub load_when: LoadWhen,
	pub content: Content,
	pub lua: LuaSection,
	/// The engine parts the module replaces.
	pub replaces: Option<Replaces>,
	/// Files that shadow another module's (or the vanilla game's) files, by namespace.
	pub overrides: BTreeMap<String, Vec<String>>,
	pub options: Vec<OptionDef>,
	pub kind: Option<Kind>,
	/// The `[shim]` table of the vanilla shim, kept as written for the shim's own reader.
	pub shim: Option<toml::Table>,
}

impl Manifest {
	/// A module that conflicts with the vanilla game is a standalone game module (spec PM2.3).
	pub fn is_standalone_game(&self) -> bool {
		self.conflicts.iter().any(|name| name == VANILLA)
	}

	/// The dependency on `vanilla`, when there is one.
	pub fn vanilla_dependency(&self) -> Option<&Dependency> {
		self.dependencies.iter().find(|d| d.namespace == VANILLA)
	}
}

/// How much of the vanilla install a dependency on `vanilla` needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mount {
	/// The shipped Lua runs (the default).
	Game,
	/// The install as content only.
	Data,
}

/// One entry of `[dependencies]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Dependency {
	pub namespace: String,
	pub requirement: VersionReq,
	pub mount: Mount,
}

/// A node a soft edge names.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NodeName {
	Module(String),
	Vanilla,
	/// A workshop mod, `mod:<id>`.
	Mod(String),
}

impl NodeName {
	/// The name as written in a manifest.
	pub fn written(&self) -> String {
		match self {
			NodeName::Module(namespace) => namespace.clone(),
			NodeName::Vanilla => VANILLA.to_owned(),
			NodeName::Mod(id) => format!("mod:{id}"),
		}
	}
}

/// `[order]`: where the module loads relative to other nodes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OrderEdges {
	pub before: Vec<NodeName>,
	pub after: Vec<NodeName>,
}

/// When a module loads (`[load] when`, spec PM2.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadWhen {
	Always,
	/// Only in debug mode.
	Debug,
	/// Only when another loaded module depends on it, or the engine needs it.
	Demand,
	/// Only when the fallback menu is shown.
	Fallback,
}

/// `[content]` (spec PM2.6): folders of the module, relative to it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Content {
	/// A folder with the shape of the install's `media`.
	pub media: Option<String>,
	/// A folder of files the module's own code names by `<namespace>:<relative path>`.
	pub assets: Option<String>,
}

/// One entry of `[lua] order`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OrderEntry {
	/// The marker `"..."`: all the other files in the default order.
	Marker,
	File(Glob),
}

/// `[lua] load`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuaLoad {
	Auto,
	/// Every file runs only when first `require`d.
	Demand,
}

/// `include = { shared = [...], client = [...], server = [...] }`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IncludeGlobs {
	pub shared: Vec<Glob>,
	pub client: Vec<Glob>,
	pub server: Vec<Glob>,
}

impl IncludeGlobs {
	pub fn for_role(&self, role: Role) -> &[Glob] {
		match role {
			Role::Shared => &self.shared,
			Role::Client => &self.client,
			Role::Server => &self.server,
		}
	}
}

/// `[lua]`: the exceptions to the Lua found by folder (spec PM2.7). A module with no `[lua]` section has the default value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LuaSection {
	/// The Lua roots, each laid out as `lua/` is; `["lua"]` when the manifest names none.
	pub roots: Vec<String>,
	/// True when `roots` was written in the manifest (a missing root folder warns only then).
	pub roots_listed: bool,
	pub include: IncludeGlobs,
	pub exclude: Vec<Glob>,
	pub order: Vec<OrderEntry>,
	pub load: LuaLoad,
	pub demand: Vec<Glob>,
	/// The file whose returned table is the entry of a replaced menu.
	pub menu: Option<String>,
	/// The file whose returned table is the entry of a replaced launcher.
	pub launcher: Option<String>,
}

/// The default Lua root (the stock's `media/lua` layout).
pub const DEFAULT_LUA_ROOT: &str = "lua";

impl Default for LuaSection {
	fn default() -> LuaSection {
		LuaSection {
			roots: vec![DEFAULT_LUA_ROOT.to_owned()],
			roots_listed: false,
			include: IncludeGlobs::default(),
			exclude: Vec::new(),
			order: Vec::new(),
			load: LuaLoad::Auto,
			demand: Vec::new(),
			menu: None,
			launcher: None,
		}
	}
}

/// An engine part a module may replace (spec PM8.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
	MenuMain,
	MenuFallback,
	UiTheme,
	DebugLauncher,
}

impl Part {
	pub fn id(self) -> &'static str {
		match self {
			Part::MenuMain => "menu.main",
			Part::MenuFallback => "menu.fallback",
			Part::UiTheme => "ui.theme",
			Part::DebugLauncher => "debug.launcher",
		}
	}
}

/// `[replaces]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replaces {
	pub parts: Vec<Part>,
	/// True when the module cannot work without the replacement.
	pub required: bool,
}

/// The kind of a module option's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKind {
	Bool,
	Number,
	Text,
	Choice,
}

/// An option's default.
#[derive(Clone, Debug, PartialEq)]
pub enum OptionValue {
	Bool(bool),
	Number(f64),
	Text(String),
}

/// One entry of `[options]`.
#[derive(Clone, Debug, PartialEq)]
pub struct OptionDef {
	pub name: String,
	pub kind: OptionKind,
	pub default: OptionValue,
	pub label: Option<String>,
	/// The values of a `choice` option.
	pub choices: Vec<String>,
}

/// The `kind` key: only the vanilla shim has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
	VanillaShim,
}
