//! The checks of a found folder against the pinned build, in order of cost, stopping at the first that decides (spec PM6.5).
//! A mismatch is a verdict with notes; nothing here blocks anything (PM6.8).

use std::path::Path;

use crate::app_record::{AppRecord, UpdateState};
use crate::file_view::{FileStat, FileView};
use crate::pin::Pin;
use crate::structure::{check_structure, jar_path};
use crate::support::{SupportClass, SupportRow, SupportTable};
use crate::verdict::{JarFacts, Note, UNKNOWN_VERSION, Verdict, Verification};

/// What a check reads and compares against.
#[derive(Clone, Copy)]
pub struct VerifyContext<'a> {
	pub view: &'a dyn FileView,
	pub pin: Pin<'a>,
	pub table: &'a SupportTable,
}

/// A jar identity stored by an earlier check: its hash is reused while the size and time still match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownJar {
	pub size_bytes: u64,
	pub modified_secs: u64,
	pub sha256: String,
}

/// Checks a Steam install: the folder with the app record that named it.
pub fn verify_steam_folder(
	context: &VerifyContext<'_>,
	folder: &Path,
	record: &AppRecord,
	known: Option<&KnownJar>,
) -> Verification {
	verify_folder(context, folder, Some(record), known)
}

/// Checks a folder the player pointed at: there is no record, so the jar's hash decides.
pub fn verify_manual_folder(
	context: &VerifyContext<'_>,
	folder: &Path,
	known: Option<&KnownJar>,
) -> Verification {
	verify_folder(context, folder, None, known)
}

pub(crate) fn verify_folder(
	context: &VerifyContext<'_>,
	folder: &Path,
	record: Option<&AppRecord>,
	known: Option<&KnownJar>,
) -> Verification {
	let mut result = start_verification(folder, record);
	let jar = jar_path(folder);
	let stat = context.view.stat(&jar);
	result.jar = stat.map(|stat| jar_facts(stat, known_hash(known, stat)));
	if result.update == UpdateState::UpdatingOrRepairing {
		result.verdict = Verdict::Deferred;
		return result;
	}
	if !structure_is_present(context, folder, &mut result) {
		return result;
	}
	let Some(stat) = stat else {
		result.notes.push(Note::JarUnreadable);
		return result;
	};
	if is_pinned_by_fast_path(&context.pin, record, stat) {
		set_row(&mut result, Verdict::Pinned, context.pin.version);
		return result;
	}
	let Some(sha256) = hash_of_jar(context, &jar, stat, known) else {
		result.notes.push(Note::JarUnreadable);
		return result;
	};
	if let Some(facts) = result.jar.as_mut() {
		facts.sha256 = Some(sha256.clone());
	}
	classify(context, record, &sha256, &mut result);
	result
}

fn start_verification(folder: &Path, record: Option<&AppRecord>) -> Verification {
	Verification {
		folder: folder.to_path_buf(),
		verdict: Verdict::Unknown,
		version: UNKNOWN_VERSION.to_string(),
		notes: Vec::new(),
		build_id: record
			.map(|record| record.build_id.clone())
			.unwrap_or_default(),
		branch: record
			.map(|record| record.branch.clone())
			.unwrap_or_default(),
		jar: None,
		update: record.map_or(UpdateState::Settled, AppRecord::update_state),
	}
}

fn jar_facts(stat: FileStat, sha256: Option<String>) -> JarFacts {
	JarFacts {
		size_bytes: stat.size_bytes,
		modified_secs: stat.modified_secs,
		sha256,
	}
}

/// The stored hash, when the stored size and time are the jar's now.
fn known_hash(known: Option<&KnownJar>, stat: FileStat) -> Option<String> {
	known
		.filter(|known| {
			known.size_bytes == stat.size_bytes && known.modified_secs == stat.modified_secs
		})
		.map(|known| known.sha256.clone())
}

/// Step 1: the folder holds the jar and `media`; otherwise the verdict is `missing` with what is not there.
fn structure_is_present(
	context: &VerifyContext<'_>,
	folder: &Path,
	result: &mut Verification,
) -> bool {
	let structure = check_structure(context.view, folder);
	if structure.is_complete() {
		return true;
	}
	if !structure.has_jar {
		result.notes.push(Note::NoJar);
	}
	if !structure.has_media {
		result.notes.push(Note::NoMedia);
	}
	result.verdict = Verdict::Missing;
	false
}

/// Step 2: the record's build id is the pin's and the jar has the pin's size: no hash is needed.
fn is_pinned_by_fast_path(pin: &Pin<'_>, record: Option<&AppRecord>, stat: FileStat) -> bool {
	record.is_some_and(|record| record.build_id == pin.build_id) && stat.size_bytes == pin.jar_size
}

/// Step 3: the jar's SHA-256, taken from the stored identity when the size and time match, else computed once.
fn hash_of_jar(
	context: &VerifyContext<'_>,
	jar: &Path,
	stat: FileStat,
	known: Option<&KnownJar>,
) -> Option<String> {
	known_hash(known, stat).or_else(|| context.view.sha256_hex(jar))
}

/// Steps 4 and 5: look the build up. A Steam build id is the authority for which build it is, so a jar equal to the pin's under
/// another build id is looked up by that build id and is not `pinned`. With no build id (a folder pointed at by hand) the jar's
/// hash is looked up instead.
fn classify(
	context: &VerifyContext<'_>,
	record: Option<&AppRecord>,
	sha256: &str,
	result: &mut Verification,
) {
	let steam_build_id = record
		.map(|record| record.build_id.as_str())
		.filter(|id| !id.is_empty());
	match steam_build_id {
		Some(build_id) => classify_by_build_id(context, build_id, sha256, result),
		None => classify_by_hash(context, sha256, result),
	}
	if record.is_none() && result.verdict != Verdict::Pinned {
		result.notes.push(Note::FoundByHand);
	}
}

fn classify_by_build_id(
	context: &VerifyContext<'_>,
	build_id: &str,
	sha256: &str,
	result: &mut Verification,
) {
	if let Some(row) = context.table.by_build_id(build_id) {
		set_from_row(result, row);
		return;
	}
	set_row(result, Verdict::Unknown, UNKNOWN_VERSION);
	if sha256.eq_ignore_ascii_case(context.pin.jar_sha256) {
		result.notes.push(Note::JarIsPinnedOtherFilesChanged);
	}
}

fn classify_by_hash(context: &VerifyContext<'_>, sha256: &str, result: &mut Verification) {
	if sha256.eq_ignore_ascii_case(context.pin.jar_sha256) {
		set_row(result, Verdict::Pinned, context.pin.version);
	} else if let Some(row) = context.table.by_jar_sha256(sha256) {
		set_from_row(result, row);
	} else {
		set_row(result, Verdict::Unknown, UNKNOWN_VERSION);
	}
}

fn set_from_row(result: &mut Verification, row: &SupportRow) {
	let verdict = match row.class {
		SupportClass::Supported => Verdict::Supported,
		SupportClass::Partly => Verdict::Partly,
		SupportClass::Unsupported => Verdict::Unsupported,
	};
	set_row(result, verdict, &row.version);
}

fn set_row(result: &mut Verification, verdict: Verdict, version: &str) {
	result.verdict = verdict;
	result.version = version.to_string();
}
