//! What a boot found: one entry per Lua file that ran, the log lines the original would print, the placeholders that
//! shipped Lua called, and the names that were missing when a file failed. Written as JSON lines for the next step
//! (`.local/engine/lua_boot_report.jsonl`).

use std::collections::BTreeMap;

use super::files::Pass;
use crate::logic::probe::lines::{FileLine, MissingModuleLine, PlaceholderLine, SummaryLine, line};

/// How one file ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileOutcome {
	Loaded,
	/// The file could not be read.
	Unreadable(String),
	/// The file did not compile.
	SyntaxError(String),
	/// The file raised an error while it ran; the part before the error did run.
	RuntimeError(String),
}

impl FileOutcome {
	fn word(&self) -> &'static str {
		match self {
			FileOutcome::Loaded => "ok",
			FileOutcome::Unreadable(_) => "unreadable",
			FileOutcome::SyntaxError(_) => "syntax",
			FileOutcome::RuntimeError(_) => "runtime",
		}
	}

	fn message(&self) -> &str {
		match self {
			FileOutcome::Loaded => "",
			FileOutcome::Unreadable(m)
			| FileOutcome::SyntaxError(m)
			| FileOutcome::RuntimeError(m) => m,
		}
	}
}

/// The name a failed file tripped over, read out of the Lua error text.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct MissingName {
	/// `global`, `field`, `method`, `local`, `upvalue` or `constant`, as the error text says.
	pub kind: String,
	pub name: String,
}

impl MissingName {
	/// `kind:name`, the key the summary groups by.
	pub fn key(&self) -> String {
		format!("{}:{}", self.kind, self.name)
	}
}

/// One Lua file that ran.
#[derive(Clone, Debug)]
pub struct FileReport {
	pub pass: Pass,
	/// Path below `media/lua` (`shared/ISUI/ISButton.lua`).
	pub path: String,
	/// True when a `require` ran it before its turn in the order.
	pub via_require: bool,
	pub outcome: FileOutcome,
	/// What the error said was nil, for a runtime error of that kind.
	pub missing: Option<MissingName>,
	/// Placeholders (API names with no implementation yet) this file called, in first-call order.
	pub placeholders: Vec<String>,
}

impl FileReport {
	/// The key [`BootReport::failures_by_first_name`] groups this file under.
	pub fn likely_cause(&self) -> String {
		if let Some(missing) = self.missing.as_ref().filter(|m| m.kind == "global") {
			return missing.key();
		}
		let last_placeholder =
			self.placeholders.iter().rev().find(|name| !name.starts_with(EVENT_PLACEHOLDER_PREFIX));
		match last_placeholder {
			Some(name) => format!("api:{name}"),
			None => format!("other:{}", short_message(self.outcome.message())),
		}
	}
}

/// Placeholders named `Events.<event>.Add` and `.Remove` (`install_events`).
const EVENT_PLACEHOLDER_PREFIX: &str = "Events.";

/// A `require` that found no file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingModule {
	pub requirer: String,
	pub module: String,
}

/// What the terms screen did on entry (spec/ui/boot-and-flow.md B5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TermsScreen {
	/// The boot did not enter the terms screen (the dedicated server).
	#[default]
	NotEntered,
	/// The Lua did not take the screen over, so it left at once.
	LeftAtOnce,
	/// The Lua took the screen over and asked it to leave.
	Exited,
	/// The Lua took the screen over and the dialog still waits for an answer.
	Waiting,
}

/// Everything a boot recorded.
#[derive(Clone, Debug, Default)]
pub struct BootReport {
	/// Files in the order they finished (a file pulled in by `require` finishes before the file that required it).
	pub files: Vec<FileReport>,
	pub missing_modules: Vec<MissingModule>,
	/// How often each placeholder was called by shipped Lua during the boot.
	pub placeholder_calls: BTreeMap<String, usize>,
	/// How often each not-yet name answered with its neutral value (the client's names of later steps), by label.
	pub not_yet_calls: BTreeMap<String, usize>,
	/// What the boot was doing when each not-yet name was first called: `load` for the Lua files, else the event.
	pub not_yet_first_context: BTreeMap<String, String>,
	/// The errors the listeners of the start events raised, with the Lua stack at the failing call.
	pub event_errors: Vec<crate::logic::host::EventError>,
	/// The names of the events fired during the boot, in order (the client boot).
	pub fired_events: Vec<String>,
	/// What the terms screen did (the client boot).
	pub terms_screen: TermsScreen,
	/// Global functions the shipped Lua defined (names that were not functions before the file passes).
	pub lua_defined_functions: Vec<String>,
	/// The log lines, in the original's style: `SEVERE` for a file that does not compile, `ERROR` for an exception,
	/// `WARN` for a failed `require`.
	pub log: Vec<String>,
}

impl BootReport {
	pub fn count(
		&self,
		matches: impl Fn(&FileOutcome) -> bool,
	) -> usize {
		self.files.iter().filter(|f| matches(&f.outcome)).count()
	}

	/// Files that ended without an error.
	pub fn loaded(&self) -> usize {
		self.count(|o| *o == FileOutcome::Loaded)
	}

	/// Files that did not compile, could not be read, or raised an error.
	pub fn failed(&self) -> usize {
		self.files.len() - self.loaded()
	}

	/// Failed files grouped by the API name most likely behind the failure, most common first. A missing global names
	/// itself. For any other failure the last placeholder the file called is the likely cause (a placeholder returns
	/// nothing, so the next use of its result fails); event registration placeholders are skipped, since a file that
	/// registers handlers calls them all the time. Files with no placeholder call are grouped by the error text.
	pub fn failures_by_first_name(&self) -> Vec<(String, Vec<String>)> {
		let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
		for file in self.files.iter().filter(|f| f.outcome != FileOutcome::Loaded) {
			groups.entry(file.likely_cause()).or_default().push(file.path.clone());
		}
		let mut groups: Vec<_> = groups.into_iter().collect();
		groups.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0)));
		groups
	}

	/// A short text summary: counts, then the failure groups.
	pub fn summary(&self) -> String {
		let mut out = format!(
			"{} files ran: {} loaded, {} failed; {} missing requires; {} Lua-defined global functions; {} placeholder names called\n",
			self.files.len(),
			self.loaded(),
			self.failed(),
			self.missing_modules.len(),
			self.lua_defined_functions.len(),
			self.placeholder_calls.len(),
		);
		for (key, files) in self.failures_by_first_name() {
			out.push_str(&format!("  {:3} {key}\n", files.len()));
		}
		out
	}

	/// The report as JSON lines: one `file` line per file that ran, one `missing_module` per failed `require`, one
	/// `placeholder` per placeholder called (with the number of calls and the first file that called it), then a
	/// `summary` line.
	pub fn to_json_lines(&self) -> Vec<String> {
		let mut lines = Vec::new();
		for file in &self.files {
			let missing = file.missing.as_ref().map(MissingName::key);
			lines.push(line(&FileLine {
				kind: "file",
				path: &file.path,
				status: file.outcome.word(),
				via_require: file.via_require,
				message: file.outcome.message(),
				missing: missing.as_deref().unwrap_or_default(),
				placeholders: &file.placeholders,
			}));
		}
		for missing in &self.missing_modules {
			lines.push(line(&MissingModuleLine {
				kind: "missing_module",
				requirer: &missing.requirer,
				module: &missing.module,
			}));
		}
		for (name, calls) in &self.placeholder_calls {
			let first = self
				.files
				.iter()
				.find(|f| f.placeholders.contains(name))
				.map_or("", |f| f.path.as_str());
			lines.push(line(&PlaceholderLine {
				kind: "placeholder",
				name,
				calls: *calls,
				first_file: first,
			}));
		}
		lines.push(line(&SummaryLine {
			kind: "summary",
			files: self.files.len(),
			loaded: self.loaded(),
			failed: self.failed(),
			missing_modules: self.missing_modules.len(),
			lua_defined_functions: self.lua_defined_functions.len(),
			placeholders_called: self.placeholder_calls.len(),
		}));
		lines
	}
}

/// The error text without its `file:line:` prefix, cut to one short line.
fn short_message(message: &str) -> String {
	let line = message.lines().next().unwrap_or_default();
	let without_position = line
		.split_once(".lua:")
		.and_then(|(_, rest)| rest.split_once(' '))
		.map_or(line, |(_, text)| text);
	without_position.chars().take(80).collect()
}

/// Reads the nil name out of a Lua error such as `attempt to call global 'foo' (a nil value)`.
pub fn missing_name_in(message: &str) -> Option<MissingName> {
	const ATTEMPTS: [&str; 4] =
		["attempt to call ", "attempt to index ", "attempt to perform ", "attempt to concatenate "];
	let first = message.lines().next()?;
	let after = ATTEMPTS.iter().find_map(|a| first.split_once(a).map(|(_, rest)| rest))?;
	let (kind, rest) = after.split_once(" '")?;
	let (name, tail) = rest.split_once('\'')?;
	if !tail.contains("nil value") {
		return None;
	}
	Some(MissingName {
		kind: kind.rsplit(' ').next().unwrap_or(kind).to_string(),
		name: name.to_string(),
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn reads_the_name_a_call_tripped_over() {
		let found =
			missing_name_in("shared/a.lua:12: attempt to call global 'getThing' (a nil value)");
		assert_eq!(
			found,
			Some(MissingName {
				kind: "global".into(),
				name: "getThing".into()
			})
		);
	}

	#[test]
	fn reads_the_field_an_index_tripped_over() {
		let found = missing_name_in("x.lua:3: attempt to index field 'Box' (a nil value)");
		assert_eq!(found.map(|m| m.key()), Some("field:Box".to_string()));
	}

	#[test]
	fn other_errors_have_no_name() {
		assert_eq!(missing_name_in("x.lua:3: boom"), None);
		assert_eq!(missing_name_in("x.lua:3: attempt to compare number with nil"), None);
	}

	#[test]
	fn short_message_drops_the_position() {
		assert_eq!(short_message("a/b.lua:4: boom\nstack"), "boom");
	}
}
