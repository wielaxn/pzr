//! The cheap check at every start after the first (spec PM6.6): read the app record (a few KB) and stat the jar; when the build id,
//! the size and the modification time equal the stored record, nothing more is done. Any difference runs the checks of PM6.5 again,
//! with one hash over the jar. Nothing is written: the caller updates the stored record only after the player confirms.

use std::path::Path;

use crate::app_record::{AppRecord, UpdateState, read_record};
use crate::verdict::{Verdict, Verification};
use crate::verify::{KnownJar, VerifyContext, verify_folder};

/// What an earlier verification stored (the facts of `install.toml` that the cheap check compares, spec PM5.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredRecord {
	/// The Steam build id at verification, empty for a folder pointed at by hand.
	pub build_id: String,
	pub jar_size: u64,
	pub jar_mtime_secs: u64,
	pub jar_sha256: String,
	pub version: String,
	pub verdict: Verdict,
}

/// What differs from the stored record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
	/// The library's record is gone or cannot be used.
	RecordUnreadable,
	/// The record's build id is not the stored one.
	BuildId { stored: String, now: String },
	/// Steam is updating or repairing the game.
	UpdateInProgress,
	/// The jar is gone.
	JarMissing,
	/// The jar's size is not the stored one.
	JarSize,
	/// The jar's modification time is not the stored one.
	JarModified,
}

/// The cheap check's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestartCheck {
	/// Nothing differs: the stored verdict stands and nothing was hashed.
	Unchanged { verdict: Verdict, version: String },
	/// Something differs: the fresh verdict (with one hash of the jar) and what changed.
	Changed {
		changes: Vec<Change>,
		fresh: Verification,
	},
}

/// Compares the record and the jar with `stored`. `library` is the Steam library of the install, or `None` for a folder pointed at
/// by hand, which has no record to read: its size and time only.
// pzr:ext D1081 a start compares the app record and the jar's size and time with the stored check and rehashes only on a difference
pub fn restart_check(
	context: &VerifyContext<'_>,
	folder: &Path,
	library: Option<&Path>,
	stored: &StoredRecord,
) -> RestartCheck {
	let record = library.and_then(|library| read_record(context.view, library, context.pin.app_id));
	let mut changes = Vec::new();
	let usable_record = match record {
		Some(Ok(record)) => Some(record),
		_ => None,
	};
	if library.is_some() && usable_record.is_none() {
		changes.push(Change::RecordUnreadable);
	}
	if let Some(record) = &usable_record {
		changes.extend(record_changes(record, stored));
	}
	changes.extend(jar_changes(context, folder, stored));
	if changes.is_empty() {
		return RestartCheck::Unchanged {
			verdict: stored.verdict,
			version: stored.version.clone(),
		};
	}
	let known = KnownJar {
		size_bytes: stored.jar_size,
		modified_secs: stored.jar_mtime_secs,
		sha256: stored.jar_sha256.clone(),
	};
	let fresh = verify_folder(context, folder, usable_record.as_ref(), Some(&known));
	RestartCheck::Changed { changes, fresh }
}

fn record_changes(record: &AppRecord, stored: &StoredRecord) -> Vec<Change> {
	let mut changes = Vec::new();
	if record.build_id != stored.build_id {
		changes.push(Change::BuildId {
			stored: stored.build_id.clone(),
			now: record.build_id.clone(),
		});
	}
	if record.update_state() == UpdateState::UpdatingOrRepairing {
		changes.push(Change::UpdateInProgress);
	}
	changes
}

fn jar_changes(context: &VerifyContext<'_>, folder: &Path, stored: &StoredRecord) -> Vec<Change> {
	let Some(stat) = context.view.stat(&crate::structure::jar_path(folder)) else {
		return vec![Change::JarMissing];
	};
	let mut changes = Vec::new();
	if stat.size_bytes != stored.jar_size {
		changes.push(Change::JarSize);
	}
	if stat.modified_secs != stored.jar_mtime_secs {
		changes.push(Change::JarModified);
	}
	changes
}
