//! What became of each module in a session, and the inputs that decide it.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use super::settings::ModuleSettings;
use crate::refusal::{Refusal, Warning};

/// What a session did with one module (spec/mods/pzr-layout.md PM2.9, PM2.4, PM3.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModuleState {
	/// It loads.
	Loaded,
	/// The manifest was refused; none of the module loads.
	Refused(Refusal),
	/// The player has not enabled it (or turned a built-in module off).
	Disabled,
	/// Enabled, and its load time (`debug`, `demand`, `fallback`) does not ask for it in this session.
	NotNeeded(String),
	/// A module or game it needs is missing, too old, too new or in a cycle.
	Unavailable(String),
	/// Refused by a conflict, a standalone game module or `only_with`.
	Rejected(String),
}

impl ModuleState {
	/// A short word for lists.
	pub fn word(&self) -> &'static str {
		match self {
			ModuleState::Loaded => "loaded",
			ModuleState::Refused(_) => "refused",
			ModuleState::Disabled => "disabled",
			ModuleState::NotNeeded(_) => "not needed",
			ModuleState::Unavailable(_) => "unavailable",
			ModuleState::Rejected(_) => "rejected",
		}
	}

	/// The reason, when there is one.
	pub fn reason(&self) -> Option<&str> {
		match self {
			ModuleState::Loaded | ModuleState::Disabled => None,
			ModuleState::Refused(refusal) => Some(&refusal.message),
			ModuleState::NotNeeded(reason)
			| ModuleState::Unavailable(reason)
			| ModuleState::Rejected(reason) => Some(reason),
		}
	}
}

/// One row of the module list.
#[derive(Clone, Debug)]
pub struct ModuleEntry {
	pub namespace: String,
	pub folder: PathBuf,
	pub state: ModuleState,
	/// The display name, when the manifest was read.
	pub name: Option<String>,
	pub version: Option<String>,
	pub warnings: Vec<Warning>,
	/// True when the module's files match the release hash list.
	pub builtin: bool,
	/// True when a shipped module has a file that differs from the release's (it is a module like any other of its namespace).
	pub changed_since_release: bool,
}

/// A workshop mod as the loader needs to know it: the shim has already applied the mod rules (version window, requirements, the enabled list), so
/// this is an enabled mod and the ids it requires.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkshopMod {
	pub id: String,
	pub requires: Vec<String>,
}

/// Everything besides the files that decides one session.
#[derive(Clone, Debug, Default)]
pub struct SessionInputs {
	pub settings: ModuleSettings,
	/// Debug mode (`when = "debug"` modules load).
	pub debug: bool,
	/// The fallback menu is shown (`when = "fallback"` modules load).
	pub fallback: bool,
	/// The installed game's version text (`42.22`), for the requirement a module puts on `vanilla`; `None` when unknown.
	pub game_version: Option<String>,
	/// The modules whose files match the release hash list (spec PM1.9).
	pub builtin: HashSet<String>,
	/// Shipped modules with a file that is changed or was added since the release; listed so the module list can say so.
	pub changed_since_release: HashSet<String>,
	/// Shipped modules that lost files: refused, with the missing files.
	pub damaged: HashMap<String, Vec<String>>,
	/// Modules the engine itself needs (the framework `ui` for the fallback menu).
	pub engine_demands: Vec<String>,
	/// The game asked for by `pzr --game NAMESPACE`; the setting `game` otherwise.
	pub game_choice: Option<String>,
	/// The enabled workshop mods in their load order.
	pub workshop_mods: Vec<WorkshopMod>,
}

/// What the session plays (spec PM3.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Game {
	Vanilla,
	/// A standalone game module.
	Module(String),
	/// No game: the client shows the fallback menu, a server refuses to start.
	None,
}

impl SessionInputs {
	/// Takes the result of the start check of the shipped files: which modules are built-in, which changed, which lost files.
	pub fn with_builtin_report(mut self, report: &crate::builtin::BuiltinReport) -> SessionInputs {
		self.builtin = report.builtin();
		self.changed_since_release = report.changed_since_release();
		self.damaged = report.damaged();
		self
	}
}
