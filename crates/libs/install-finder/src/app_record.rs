//! The app record of the game: `steamapps/appmanifest_108600.acf` of a library (spec PM6.4). Only the keys the finder needs are
//! read; a missing key is a plain answer, not a failure of the whole file.

use std::path::Path;

use crate::file_view::FileView;
use crate::steam_roots::STEAMAPPS_FOLDER;
use crate::vdf::{VdfError, parse_vdf, table_of, text_of};

/// The file name of an app's record.
pub fn record_file_name(app_id: u64) -> String {
	format!("appmanifest_{app_id}.acf")
}

/// `StateFlags` of a game that is fully installed.
pub const STATE_FULLY_INSTALLED: u32 = 4;

const RECORD_ROOT_KEY: &str = "AppState";
const APP_ID_KEY: &str = "appid";
const INSTALL_DIR_KEY: &str = "installdir";
const BUILD_ID_KEY: &str = "buildid";
const STATE_FLAGS_KEY: &str = "StateFlags";
const TARGET_BUILD_ID_KEY: &str = "TargetBuildID";
const BRANCH_TABLES: [&str; 2] = ["UserConfig", "MountedConfig"];
const BRANCH_KEY: &str = "BetaKey";

/// What the app record says about the installed game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppRecord {
	pub app_id: u64,
	/// The folder name under `steamapps/common`.
	pub install_dir: String,
	/// The installed build id, empty when the record has none.
	pub build_id: String,
	/// `StateFlags`; `None` when the record has none.
	pub state_flags: Option<u32>,
	/// `TargetBuildID`, empty or `0` when no update is wanted.
	pub target_build_id: String,
	/// The beta branch key; empty is the public branch.
	pub branch: String,
}

/// Why a record is not used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordProblem {
	/// The file is not in Valve's text format.
	NotReadable(VdfError),
	/// The file has no table of the app state.
	NoAppState,
	/// The record is for another app than the one asked for, or has no app id.
	WrongApp,
	/// The record has no `installdir`.
	NoInstallDir,
}

/// The state of the installed game as Steam keeps it (spec PM6.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateState {
	/// Fully installed and no other build wanted.
	Settled,
	/// `StateFlags` is not 4: Steam is updating or repairing the game.
	UpdatingOrRepairing,
	/// Fully installed, but a build other than the installed one is wanted.
	UpdatePending,
}

impl AppRecord {
	/// Reads the text of a record of `app_id`.
	pub fn parse(text: &str, app_id: u64) -> Result<Self, RecordProblem> {
		let entries = parse_vdf(text).map_err(RecordProblem::NotReadable)?;
		let state = table_of(&entries, RECORD_ROOT_KEY).ok_or(RecordProblem::NoAppState)?;
		let found_id = text_of(state, APP_ID_KEY).and_then(|text| text.trim().parse::<u64>().ok());
		if found_id != Some(app_id) {
			return Err(RecordProblem::WrongApp);
		}
		let install_dir = text_of(state, INSTALL_DIR_KEY)
			.filter(|name| !name.is_empty())
			.ok_or(RecordProblem::NoInstallDir)?;
		Ok(Self {
			app_id,
			install_dir: install_dir.to_string(),
			build_id: text_of(state, BUILD_ID_KEY)
				.unwrap_or_default()
				.trim()
				.to_string(),
			state_flags: text_of(state, STATE_FLAGS_KEY).and_then(|text| text.trim().parse().ok()),
			target_build_id: text_of(state, TARGET_BUILD_ID_KEY)
				.unwrap_or_default()
				.trim()
				.to_string(),
			branch: branch_of(state),
		})
	}

	/// Whether Steam is updating, has an update pending, or neither.
	pub fn update_state(&self) -> UpdateState {
		if self.state_flags != Some(STATE_FULLY_INSTALLED) {
			UpdateState::UpdatingOrRepairing
		} else if self.update_is_wanted() {
			UpdateState::UpdatePending
		} else {
			UpdateState::Settled
		}
	}

	fn update_is_wanted(&self) -> bool {
		let wanted = self.target_build_id.as_str();
		!wanted.is_empty() && wanted != "0" && wanted != self.build_id
	}
}

/// The branch from `UserConfig`, else `MountedConfig`; empty when neither names one (the public branch).
fn branch_of(state: &[crate::vdf::VdfEntry]) -> String {
	BRANCH_TABLES
		.iter()
		.filter_map(|name| table_of(state, name))
		.filter_map(|table| text_of(table, BRANCH_KEY))
		.find(|key| !key.is_empty())
		.unwrap_or_default()
		.to_string()
}

/// Reads the record of `app_id` in a library, or `None` when the library has no such file; a file that cannot be used is the problem.
pub fn read_record(
	view: &dyn FileView,
	library: &Path,
	app_id: u64,
) -> Option<Result<AppRecord, RecordProblem>> {
	let file = library
		.join(STEAMAPPS_FOLDER)
		.join(record_file_name(app_id));
	let text = view.read_text(&file)?;
	Some(AppRecord::parse(&text, app_id))
}
