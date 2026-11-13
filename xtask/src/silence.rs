//! The silence lint: every launcher file under `tools/` that starts a client must carry the silencing for it
//! (docs/design/audio.md, section 6, task A12; docs/parity/oracle.md, "Audio must be silenced").
//!
//! Two kinds of client are started from tools:
//! - **Our client** (`pz-client`): the launcher must name `PZR_AUDIO`, the variable that forces its audio mode
//!   (`tools/audio/silence.py` makes the check at the start), or pass the stock word `-nosound` (spec `spec/ui/command-line.md` CL56).
//! - **The stock game** (`ProjectZomboid64`): the launcher must use `silent_audio_env` (private runtime folder, no route to
//!   the sound server, null ALSA) and the `pactl` stream watch of `tools/protocol/capture.py`.
//!
//! A file that only builds the client, lists processes or documents the name does not start it: a start is a `Popen(` in a
//! file that names the client.

/// What a launcher of one kind of client must contain.
pub struct Rule {
	/// The text that says a file names this client.
	pub client_marker: &'static str,
	/// Texts of which the launcher must contain at least one.
	pub required_any: &'static [&'static str],
	/// What to tell the author when one is missing.
	pub advice: &'static str,
}

/// The text that says a file starts a process.
const START_MARKER: &str = "Popen(";

/// The rules, one per kind of client.
pub const RULES: &[Rule] = &[
	Rule {
		client_marker: "pz-client",
		required_any: &["PZR_AUDIO", "-nosound"],
		advice: "export PZR_AUDIO=nosound for the client (tools/audio/silence.py: silent_client_env and require_silent_audio) or pass -nosound",
	},
	Rule {
		client_marker: "ProjectZomboid64",
		required_any: &["silent_audio_env"],
		advice: "start the game with silent_audio_env (tools/protocol/capture.py) and keep the pactl stream watch",
	},
];

/// Launcher files that must keep the stream watch, whatever else changes.
pub const STREAM_WATCH_FILES: &[(&str, &str)] = &[("tools/protocol/capture.py", "pactl")];

/// The problems of one launcher file's text, as messages for the author.
pub fn check_launcher(path: &str, text: &str) -> Vec<String> {
	if !text.contains(START_MARKER) {
		return Vec::new();
	}
	let mut problems = Vec::new();
	for rule in RULES {
		if !text.contains(rule.client_marker) {
			continue;
		}
		if !rule.required_any.iter().any(|required| text.contains(required)) {
			problems.push(format!(
				"{path}: starts {} without `{}`: {}",
				rule.client_marker,
				rule.required_any.join("` or `"),
				rule.advice
			));
		}
	}
	problems
}

/// The problems of a file that must keep its sound-stream watch.
pub fn check_stream_watch(path: &str, text: &str) -> Option<String> {
	let (_, marker) = STREAM_WATCH_FILES.iter().find(|(file, _)| *file == path)?;
	(!text.contains(marker)).then(|| {
		format!(
			"{path}: the `{marker}` sound-stream watch is gone; a client that makes sound must be killed"
		)
	})
}

/// Whether a repository-relative path is a launcher candidate: a Python or shell file under `tools/`, not a test.
pub fn is_launcher_candidate(path: &str) -> bool {
	path.starts_with("tools/")
		&& (path.ends_with(".py") || path.ends_with(".sh"))
		&& !path.contains("/__pycache__/")
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_file_that_starts_our_client_needs_the_audio_variable() {
		let bad = "subprocess.Popen([\"target/release/pz-client\"])";
		let problems = check_launcher("tools/x.py", bad);
		assert_eq!(problems.len(), 1);
		assert!(problems[0].contains("PZR_AUDIO"));
		let good = "env['PZR_AUDIO'] = 'nosound'\nsubprocess.Popen([\"target/release/pz-client\"])";
		assert!(check_launcher("tools/x.py", good).is_empty());
		let by_word = "subprocess.Popen([\"target/release/pz-client\", \"-nosound\", \"pzr\"])";
		assert!(check_launcher("tools/x.py", by_word).is_empty());
	}

	#[test]
	fn a_file_that_only_builds_or_names_the_client_is_not_a_launcher() {
		let build = "subprocess.run(['cargo', 'build', '-p', 'pz-client'])";
		assert!(check_launcher("tools/x.py", build).is_empty());
	}

	#[test]
	fn a_file_that_starts_the_stock_game_needs_the_silent_environment() {
		let bad = "Popen(['ProjectZomboid64'])";
		assert_eq!(check_launcher("tools/y.py", bad).len(), 1);
		let good = "env.update(silent_audio_env(d)); Popen(['ProjectZomboid64'])";
		assert!(check_launcher("tools/y.py", good).is_empty());
	}

	#[test]
	fn the_capture_launcher_must_keep_its_stream_watch() {
		assert!(check_stream_watch("tools/protocol/capture.py", "def f(): pass").is_some());
		assert!(check_stream_watch("tools/protocol/capture.py", "pactl('list')").is_none());
		assert!(check_stream_watch("tools/other.py", "").is_none());
	}

	#[test]
	fn only_tool_scripts_are_candidates() {
		assert!(is_launcher_candidate(
			"tools/parity/client_window/run_client.py"
		));
		assert!(!is_launcher_candidate("crates/client/src/main.rs"));
		assert!(!is_launcher_candidate("tools/parity/x/__pycache__/a.py"));
	}
}
