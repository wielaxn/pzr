//! The answer of a check: the verdict, the notes that explain it, and the facts of the jar it rests on (spec PM6.5, PM10.4).

use std::path::PathBuf;

use crate::app_record::UpdateState;

/// How the found copy stands against the engine's table of builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
	/// The pinned build.
	Pinned,
	/// A build of the table that the engine covers fully.
	Supported,
	/// A build of the table that the engine covers in part.
	Partly,
	/// A build of the table that the engine does not cover.
	Unsupported,
	/// A build the table does not know.
	Unknown,
	/// The folder is not an install: the jar or `media` is missing.
	Missing,
	/// Steam is updating or repairing the game: no verdict yet, and not a failure.
	Deferred,
}

impl Verdict {
	/// The word written in `install.toml` (spec PM5.3). `Deferred` is never written: it is a state of the moment.
	pub fn as_word(self) -> &'static str {
		match self {
			Self::Pinned => "pinned",
			Self::Supported => "supported",
			Self::Partly => "partly",
			Self::Unsupported => "unsupported",
			Self::Unknown => "unknown",
			Self::Missing => "missing",
			Self::Deferred => "deferred",
		}
	}

	/// The verdict a word of `install.toml` names.
	pub fn from_word(word: &str) -> Option<Self> {
		[
			Self::Pinned,
			Self::Supported,
			Self::Partly,
			Self::Unsupported,
			Self::Unknown,
			Self::Missing,
		]
		.into_iter()
		.find(|verdict| verdict.as_word() == word)
	}
}

/// A fact that the Status page puts in words next to the verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
	/// The folder has no `projectzomboid.jar`.
	NoJar,
	/// The folder has no `media` folder.
	NoMedia,
	/// The jar could not be read to be hashed.
	JarUnreadable,
	/// The jar is the pinned one under another Steam build id: other files changed.
	JarIsPinnedOtherFilesChanged,
	/// The folder was pointed at by hand: there is no Steam build id to go by.
	FoundByHand,
}

/// What is known of the jar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JarFacts {
	pub size_bytes: u64,
	pub modified_secs: u64,
	/// The SHA-256, when it was computed or known from an earlier check of the same size and time.
	pub sha256: Option<String>,
}

/// The result of checking one folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verification {
	pub folder: PathBuf,
	pub verdict: Verdict,
	/// The game's version text from the table, or `unknown`.
	pub version: String,
	pub notes: Vec<Note>,
	/// The Steam build id of the record, empty for a folder pointed at by hand.
	pub build_id: String,
	/// The Steam beta key of the record; empty is the public branch.
	pub branch: String,
	pub jar: Option<JarFacts>,
	pub update: UpdateState,
}

/// The version text when the table does not know the build.
pub const UNKNOWN_VERSION: &str = "unknown";
