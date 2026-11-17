//! The search and its verdict as plain text lines, for a command that prints them (`pzr install check`, a later task) and for the
//! example of this crate.

use crate::app_record::UpdateState;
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
