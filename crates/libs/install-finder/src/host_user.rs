//! The user the host runs the program as, read from two host files and never guessed (spec PM6.15, PM6.16, PM6.17).
//!
//! pzr:ext D1595 under Wine the host user comes from the host's own status and passwd files, never from the Windows user name; the stock needs neither

use crate::file_view::{DriveFolder, FileView};
use crate::path_spelling::linux_to_windows;

/// The host's file that names the running process's user id.
const STATUS_FILE: &str = "/proc/self/status";
/// The host's user table.
const PASSWD_FILE: &str = "/etc/passwd";
const UID_LINE_KEY: &str = "Uid:";
const PASSWD_FIELD_SEPARATOR: char = ':';
const PASSWD_MIN_FIELDS: usize = 7;
const PASSWD_UID_FIELD: usize = 2;
const PASSWD_NAME_FIELD: usize = 0;
const PASSWD_HOME_FIELD: usize = 5;
/// The drive that shows the host's root folder.
const HOST_ROOT_DRIVE: char = 'z';
const HOST_ROOT_FOLDER: &str = "/";

/// The host user: numeric id, name and home folder (a Linux path).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostUser {
	pub id: u64,
	pub name: String,
	pub home: String,
}

/// Why the host user could not be read. Nothing is tried instead (PM6.16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostUserFailure {
	StatusUnreadable,
	NoUidLine,
	PasswdUnreadable,
	UidNotInPasswd,
	HomeMissing,
	/// The drive `Z:` names a folder other than the host's root, so the two files cannot be the host's (PM6.17).
	ZIsNotHostRoot,
}

impl HostUserFailure {
	/// The short name of the failure.
	pub fn word(self) -> &'static str {
		match self {
			Self::StatusUnreadable => "status unreadable",
			Self::NoUidLine => "no uid line",
			Self::PasswdUnreadable => "passwd unreadable",
			Self::UidNotInPasswd => "uid not in passwd",
			Self::HomeMissing => "home missing",
			Self::ZIsNotHostRoot => "z: is not the host root",
		}
	}

	/// The failure as a plain sentence for the report.
	pub fn sentence(self) -> String {
		let reason = match self {
			Self::StatusUnreadable => format!("`{STATUS_FILE}` is not readable"),
			Self::NoUidLine => format!("`{STATUS_FILE}` has no user id line"),
			Self::PasswdUnreadable => format!("`{PASSWD_FILE}` is not readable"),
			Self::UidNotInPasswd => format!("the user id is not in `{PASSWD_FILE}`"),
			Self::HomeMissing => format!("the user's line in `{PASSWD_FILE}` has no home folder"),
			Self::ZIsNotHostRoot => "the drive Z: is not the host's root folder".to_string(),
		};
		format!("could not read the host user: {reason}")
	}
}

impl std::fmt::Display for HostUserFailure {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter.write_str(self.word())
	}
}

/// Reads the host user through the drive `Z:`: first checks that `Z:` is the host's root, then reads the two files once.
pub fn read_host_user(view: &dyn FileView) -> Result<HostUser, HostUserFailure> {
	if z_names_another_folder(view) {
		return Err(HostUserFailure::ZIsNotHostRoot);
	}
	let status = read_host_file(view, STATUS_FILE).ok_or(HostUserFailure::StatusUnreadable)?;
	let id = user_id_of_status(&status).ok_or(HostUserFailure::NoUidLine)?;
	let passwd = read_host_file(view, PASSWD_FILE).ok_or(HostUserFailure::PasswdUnreadable)?;
	let line = first_passwd_line_of(&passwd, id).ok_or(HostUserFailure::UidNotInPasswd)?;
	user_of_passwd_line(id, &line).ok_or(HostUserFailure::HomeMissing)
}

fn z_names_another_folder(view: &dyn FileView) -> bool {
	match view.drive_folder(HOST_ROOT_DRIVE) {
		DriveFolder::Folder(folder) => {
			folder.trim_end_matches('/') != HOST_ROOT_FOLDER.trim_end_matches('/')
		}
		DriveFolder::NotMapped | DriveFolder::Unknown => false,
	}
}

fn read_host_file(view: &dyn FileView, host_path: &str) -> Option<String> {
	let windows = linux_to_windows(host_path).ok()?;
	view.read_text(std::path::Path::new(&windows))
}

/// The first number of the `Uid:` line (real, effective, saved and file-system ids follow; the first is used).
fn user_id_of_status(status: &str) -> Option<u64> {
	status
		.split('\n')
		.map(|line| line.strip_suffix('\r').unwrap_or(line))
		.filter_map(|line| line.strip_prefix(UID_LINE_KEY))
		.find_map(|numbers| numbers.split_whitespace().next()?.parse().ok())
}

/// The first line, in file order, whose user id field is `id`; lines that are empty, comments or too short are skipped.
fn first_passwd_line_of(passwd: &str, id: u64) -> Option<Vec<String>> {
	passwd
		.split('\n')
		.map(|line| line.strip_suffix('\r').unwrap_or(line))
		.filter(|line| !line.is_empty() && !line.starts_with('#'))
		.map(|line| {
			line.split(PASSWD_FIELD_SEPARATOR)
				.map(str::to_string)
				.collect::<Vec<_>>()
		})
		.filter(|fields| fields.len() >= PASSWD_MIN_FIELDS)
		.find(|fields| fields[PASSWD_UID_FIELD].parse::<u64>().ok() == Some(id))
}

fn user_of_passwd_line(id: u64, fields: &[String]) -> Option<HostUser> {
	let home = &fields[PASSWD_HOME_FIELD];
	if !home.starts_with('/') {
		return None;
	}
	Some(HostUser {
		id,
		name: fields[PASSWD_NAME_FIELD].clone(),
		home: home.clone(),
	})
}
