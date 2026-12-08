//! The search and its verdict as plain text lines, for a command that prints them (`pzr install check`, a later task) and for the
//! example of this crate.

use std::path::Path;

use crate::app_record::UpdateState;
use crate::environment::Environment;
use crate::file_view::FileView;
use crate::path_text::{PathAnswer, Spelling, convert_text};
use crate::search::{InstallSearch, SearchProblem};
use crate::verdict::{Note, Verification};

/// One line per fact: the roots and libraries looked at, the folder found, the build and branch, the verdict and its notes.
pub fn describe(search: &InstallSearch, verification: Option<&Verification>) -> String {
	let mut lines = Vec::new();
	for root in &search.steam_roots {
		lines.push(format!("steam root: {}", root.display()));
	}
	for library in &search.libraries_checked {
		lines.push(format!("library: {}", library.display()));
	}
	for problem in &search.problems {
		lines.push(format!("problem: {}", describe_problem(problem)));
	}
	match &search.install {
		Some(install) => {
			lines.push(format!("install folder: {}", install.folder.display()));
			lines.push(format!("build id: {}", install.record.build_id));
			lines.push(format!("branch: {}", branch_text(&install.record.branch)));
			lines.push(format!("state flags: {:?}", install.record.state_flags));
		}
		None => lines.push("install: not found".to_string()),
	}
	if let Some(verification) = verification {
		lines.extend(describe_verification(verification));
	}
	lines.join("\n")
}

fn describe_verification(verification: &Verification) -> Vec<String> {
	let mut lines = vec![
		format!("verdict: {}", verification.verdict.as_word()),
		format!("version: {}", verification.version),
	];
	if let Some(jar) = &verification.jar {
		lines.push(format!(
			"jar: {} bytes, modified {}",
			jar.size_bytes, jar.modified_secs
		));
		if let Some(sha256) = &jar.sha256 {
			lines.push(format!("jar sha256: {sha256}"));
		}
	}
	match verification.update {
		UpdateState::Settled => {}
		UpdateState::UpdatingOrRepairing => {
			lines.push("steam is updating or repairing the game".to_string())
		}
		UpdateState::UpdatePending => lines.push("an update is pending".to_string()),
	}
	lines.extend(
		verification
			.notes
			.iter()
			.map(|note| format!("note: {}", note_text(*note))),
	);
	lines
}

fn branch_text(branch: &str) -> &str {
	if branch.is_empty() {
		"(public)"
	} else {
		branch
	}
}

fn note_text(note: Note) -> &'static str {
	match note {
		Note::NoJar => "the folder has no projectzomboid.jar",
		Note::NoMedia => "the folder has no media folder",
		Note::JarUnreadable => "the jar could not be read",
		Note::JarIsPinnedOtherFilesChanged => "the jar is the pinned one; other files changed",
		Note::FoundByHand => "found by hand",
	}
}

fn describe_problem(problem: &SearchProblem) -> String {
	match problem {
		SearchProblem::NoSteamRoot => "no Steam folder found".to_string(),
		SearchProblem::LibraryList { root, problem } => {
			format!("library list of {} is {problem:?}", root.display())
		}
		SearchProblem::LibraryUnreadable { library } => {
			format!("library {} is unreadable", library.display())
		}
		SearchProblem::Record { library, problem } => {
			format!("record in {} is not usable: {problem:?}", library.display())
		}
		SearchProblem::FolderNotAnInstall { folder, structure } => format!(
			"{} is not an install (jar: {}, media: {})",
			folder.display(),
			structure.has_jar,
			structure.has_media
		),
	}
}

/// The Wine case of the machine as lines: whether it runs under Wine or Proton, the prefix, the Proton variables, the host user or
/// the failed read in plain words (spec PM6.16). One line, `wine: none`, on a machine with no Wine.
pub fn describe_machine(environment: &Environment) -> String {
	let wine = &environment.wine;
	let mut lines = vec![format!("wine: {}", wine.word())];
	if let Some(host) = wine.host() {
		lines.push(format!(
			"wine prefix: {}",
			host.prefix.as_deref().unwrap_or("(not set)")
		));
		match &host.user {
			Ok(user) => lines.push(format!(
				"host user: {} (uid {}), home {}",
				user.name, user.id, user.home
			)),
			Err(failure) => lines.push(failure.sentence()),
		}
	}
	if let Some(variables) = wine.proton() {
		lines.push(format!("proton data path: {}", variables.data_path));
		lines.push(format!(
			"proton app id: {}",
			variables.app_id.as_deref().unwrap_or("(not set)")
		));
		lines.push(format!(
			"proton client install path: {}",
			variables
				.client_install_path
				.as_deref()
				.unwrap_or("(not set)")
		));
	}
	lines.join("\n")
}

/// A path in both spellings, one line each, for a folder the finder found (spec PM6.26). A spelling the build does not have is left out.
pub fn describe_spellings(
	view: &dyn FileView,
	environment: &Environment,
	label: &str,
	path: &Path,
) -> String {
	let typed = convert_text(view, environment, &path.to_string_lossy());
	let PathAnswer::Path { windows, host } = typed.answer else {
		return format!("{label}: {}", path.display());
	};
	let mut lines = Vec::new();
	for (name, spelling) in [("windows spelling", windows), ("host spelling", host)] {
		match spelling {
			Spelling::Known(text) => lines.push(format!("{label} ({name}): {text}")),
			Spelling::NotHandled(reason) => {
				lines.push(format!("{label} ({name}): not handled ({reason})"))
			}
			Spelling::NotApplicable => {}
		}
	}
	lines.join("\n")
}
