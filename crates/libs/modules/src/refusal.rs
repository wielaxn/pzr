//! Why a module is refused, and what a manifest only warns about (spec/mods/pzr-layout.md PM2.8, PM2.9).

use std::fmt;

/// The kind of a refusal; the message holds the details.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalKind {
	/// The file is not valid TOML.
	Syntax,
	/// A required key is missing.
	MissingKey,
	/// A value has the wrong type.
	WrongType,
	/// The namespace is not `[a-z][a-z0-9_]{1,31}`.
	BadNamespace,
	/// The namespace is one of the reserved words.
	ReservedNamespace,
	/// The namespace differs from the folder name.
	FolderMismatch,
	/// The module asks for a newer module API than the engine has.
	ApiTooNew,
	/// The module was written for an API older than the engine still accepts.
	ApiTooOld,
	/// A value is of the right type but not allowed (a bad mount, a bad part name, a version that is not semver).
	BadValue,
	/// A glob pattern has a syntax error.
	BadGlob,
	/// The module has a wasm entry and this engine build has no wasm runtime.
	WasmEntry,
	/// The files could not be read.
	Unreadable,
}

/// A module that is listed with its reason and not loaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
	pub kind: RefusalKind,
	pub message: String,
}

impl Refusal {
	pub fn new(kind: RefusalKind, message: impl Into<String>) -> Refusal {
		Refusal {
			kind,
			message: message.into(),
		}
	}
}

impl fmt::Display for Refusal {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(&self.message)
	}
}

impl std::error::Error for Refusal {}

/// A problem that does not stop a module from loading; shown in the module's list entry and the log. The release gate fails on any warning
/// of a shipped module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Warning {
	/// A key or a table the manifest format does not have (ignored, as the stock ignores unknown `mod.info` keys).
	UnknownKey { path: String },
	/// `only_with` is the discouraged whitelist.
	OnlyWith,
	/// A pattern (or a `roots` folder) that matches no file.
	MatchesNothing {
		section: &'static str,
		pattern: String,
	},
	/// A file that is both ordered and excluded; the exclude wins.
	OrderedAndExcluded { file: String },
	/// A second `"..."` in `order`; ignored.
	SecondMarker,
	/// A file that is both ordered and on demand; the order has no effect on it.
	OrderedAndOnDemand { file: String },
}

impl fmt::Display for Warning {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Warning::UnknownKey { path } => write!(f, "unknown key `{path}` is ignored"),
			Warning::OnlyWith => f.write_str(ONLY_WITH_WARNING),
			Warning::MatchesNothing { section, pattern } => {
				write!(f, "`{section}` entry `{pattern}` matches no file")
			}
			Warning::OrderedAndExcluded { file } => {
				write!(f, "`{file}` is both ordered and excluded; the exclude wins")
			}
			Warning::SecondMarker => f.write_str("a second \"...\" marker in `order` is ignored"),
			Warning::OrderedAndOnDemand { file } => write!(
				f,
				"`{file}` is both ordered and on demand; the order has no effect on it"
			),
		}
	}
}

/// The words of the `only_with` warning (spec PM2.3).
pub const ONLY_WITH_WARNING: &str = "only_with makes this module refuse every module you did not list, including ones that cannot affect it; prefer conflicts";
