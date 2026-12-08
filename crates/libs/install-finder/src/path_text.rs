//! Text to path (spec PM6.21, PM6.23, PM6.25, PM6.26): one function turns the text a player typed, pasted or picked into the Windows
//! spelling, the host spelling or one named refusal. The finder owns the rule; the installer only calls it.
//!
//! pzr:ext D1595 a typed folder text is answered in both spellings (the `Z:` one the program uses under Wine and the Linux one the player knows); the stock has no such box

use crate::environment::{Environment, Os};
use crate::file_view::{DriveFolder, FileView};
use crate::host_user::HostUserFailure;
use crate::path_spelling::{
	PathRefusal, drive_spelling, host_spelling_of_names, linux_names, linux_to_windows,
	names_under_host_folder, split_drive_text,
};

const QUOTE_MARKS: [char; 2] = ['"', '\''];
const NETWORK_PREFIX: &str = "\\\\";
const HOME_MARK: char = '~';
const NOT_HANDLED_NO_WINE: &str = "no Wine";
const NOT_HANDLED_NETWORK: &str = "network path";
const NOT_HANDLED_MAPPINGS: &str = "the drive mappings cannot be read";

/// One spelling of a path, or why there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spelling {
	Known(String),
	/// There is a path, but this spelling cannot be made; carries the reason.
	NotHandled(String),
	/// The build has no such spelling (the Linux build has no `Z:`).
	NotApplicable,
}

/// What a typed text came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathAnswer {
	/// Nothing typed: not an error, nothing is shown.
	Empty,
	Refused(PathRefusal),
	Path {
		windows: Spelling,
		host: Spelling,
	},
}

/// The answer with the text as the player wrote it, to put back in the box (PM6.26).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedPath {
	pub typed: String,
	pub answer: PathAnswer,
}

/// Which kind of machine answers the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Build {
	LinuxOrMac,
	NativeWindows,
	Wine,
}

/// How the text is spelled.
enum Shape<'a> {
	Drive {
		prefix: &'a str,
		names: Vec<&'a str>,
		only_the_drive: bool,
	},
	Network,
	Linux,
	HomeOfPlayer,
	HomeOfOther,
	Relative,
}

/// Answers a typed text for the machine described by `environment`. The disk is asked only for the host folder of a drive other
/// than `Z:`, and only when the text is spelled with one (PM6.24).
pub fn convert_text(view: &dyn FileView, environment: &Environment, typed: &str) -> TypedPath {
	let trimmed = trimmed_text(typed);
	let answer = if trimmed.is_empty() {
		PathAnswer::Empty
	} else {
		answer_for(view, environment, build_of(environment), trimmed)
	};
	TypedPath {
		typed: typed.to_string(),
		answer,
	}
}

fn build_of(environment: &Environment) -> Build {
	match environment.os {
		Os::Windows if environment.wine.is_under_wine() => Build::Wine,
		Os::Windows => Build::NativeWindows,
		Os::Linux | Os::MacOs => Build::LinuxOrMac,
	}
}

/// Trims spaces, tabs and line ends; then removes one pair of the same quote mark and trims again (PM6.21 step 1).
fn trimmed_text(typed: &str) -> &str {
	let trimmed = typed.trim();
	let quoted = trimmed.len() >= 2
		&& QUOTE_MARKS
			.iter()
			.any(|mark| trimmed.starts_with(*mark) && trimmed.ends_with(*mark));
	if quoted {
		return trimmed[1..trimmed.len() - 1].trim();
	}
	trimmed
}

fn shape_of(text: &str) -> Shape<'_> {
	if text.starts_with(NETWORK_PREFIX) {
		return Shape::Network;
	}
	if let Some((prefix, names)) = split_drive_text(text) {
		return Shape::Drive {
			only_the_drive: prefix.len() == text.len(),
			prefix,
			names,
		};
	}
	if text.starts_with('/') {
		return Shape::Linux;
	}
	if text == "~" || text.starts_with("~/") {
		return Shape::HomeOfPlayer;
	}
	if text.starts_with(HOME_MARK) {
		return Shape::HomeOfOther;
	}
	Shape::Relative
}

fn answer_for(
	view: &dyn FileView,
	environment: &Environment,
	build: Build,
	text: &str,
) -> PathAnswer {
	match (shape_of(text), build) {
		(Shape::Relative, _) => PathAnswer::Refused(PathRefusal::NotAFullPath),
		(Shape::Drive { .. } | Shape::Network, Build::LinuxOrMac) => {
			PathAnswer::Refused(PathRefusal::WindowsPathOnLinux)
		}
		(Shape::Linux | Shape::HomeOfPlayer | Shape::HomeOfOther, Build::NativeWindows) => {
			PathAnswer::Refused(PathRefusal::LinuxPathOnWindows)
		}
		(Shape::HomeOfOther, _) => PathAnswer::Refused(PathRefusal::TildeNameNotHandled),
		(Shape::Network, _) => PathAnswer::Path {
			windows: Spelling::Known(text.to_string()),
			host: Spelling::NotHandled(NOT_HANDLED_NETWORK.to_string()),
		},
		(
			Shape::Drive {
				only_the_drive: true,
				..
			},
			_,
		) => PathAnswer::Refused(PathRefusal::NotAFullPath),
		(Shape::Drive { prefix, names, .. }, build) => {
			drive_answer(view, environment, build, prefix, &names)
		}
		(Shape::Linux, build) => linux_answer(build, text),
		(Shape::HomeOfPlayer, build) => home_answer(environment, build, text),
	}
}

fn drive_answer(
	view: &dyn FileView,
	environment: &Environment,
	build: Build,
	prefix: &str,
	names: &[&str],
) -> PathAnswer {
	let host = match build {
		Build::Wine => host_of_drive(view, environment, prefix, names),
		_ => Spelling::NotHandled(NOT_HANDLED_NO_WINE.to_string()),
	};
	PathAnswer::Path {
		windows: Spelling::Known(drive_spelling(prefix, names)),
		host,
	}
}

/// The host spelling of a drive path under Wine: `Z:` when it is known to be the host root, another drive by its mapping (PM6.23).
fn host_of_drive(
	view: &dyn FileView,
	environment: &Environment,
	prefix: &str,
	names: &[&str],
) -> Spelling {
	let letter = prefix.chars().next().unwrap_or('z').to_ascii_lowercase();
	if letter == 'z' {
		return host_of_z_path(environment, names);
	}
	match view.drive_folder(letter) {
		DriveFolder::Folder(folder) => Spelling::Known(names_under_host_folder(&folder, names)),
		DriveFolder::NotMapped => Spelling::NotHandled(format!(
			"drive {}: is not mapped",
			letter.to_ascii_uppercase()
		)),
		DriveFolder::Unknown => Spelling::NotHandled(NOT_HANDLED_MAPPINGS.to_string()),
	}
}

fn host_of_z_path(environment: &Environment, names: &[&str]) -> Spelling {
	match failure_of_host_user(environment) {
		None => Spelling::Known(host_spelling_of_names(names)),
		Some(failure) => {
			Spelling::NotHandled(format!("Z: is not known to be the host root: {failure}"))
		}
	}
}

fn failure_of_host_user(environment: &Environment) -> Option<HostUserFailure> {
	environment.wine.host()?.user.as_ref().err().copied()
}

/// A Linux text: under Wine both spellings, on Linux and macOS the tidied host spelling only (PM6.21 step 4).
fn linux_answer(build: Build, text: &str) -> PathAnswer {
	let host = host_spelling_of_names(&linux_names(text));
	match build {
		Build::LinuxOrMac => PathAnswer::Path {
			windows: Spelling::NotApplicable,
			host: Spelling::Known(host),
		},
		_ => match linux_to_windows(text) {
			Ok(windows) => PathAnswer::Path {
				windows: Spelling::Known(windows),
				host: Spelling::Known(host),
			},
			Err(refusal) => PathAnswer::Refused(refusal),
		},
	}
}

/// `~` or `~/...`: the host's home replaces the mark, then the Linux rule (PM6.21 step 5).
fn home_answer(environment: &Environment, build: Build, text: &str) -> PathAnswer {
	match home_text(environment, build) {
		Ok(home) => linux_answer(build, &format!("{home}{}", &text[HOME_MARK.len_utf8()..])),
		Err(reason) => PathAnswer::Refused(PathRefusal::HomeUnknown(reason)),
	}
}

fn home_text(environment: &Environment, build: Build) -> Result<String, String> {
	if build == Build::Wine {
		let host = environment
			.wine
			.host()
			.ok_or_else(|| "no Wine".to_string())?;
		return host
			.user
			.as_ref()
			.map(|user| user.home.clone())
			.map_err(|failure| failure.word().to_string());
	}
	environment
		.home
		.as_ref()
		.map(|home| home.to_string_lossy().into_owned())
		.ok_or_else(|| "no home folder".to_string())
}
