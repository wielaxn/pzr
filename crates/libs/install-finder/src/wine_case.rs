//! Whether the program runs inside Wine or Proton, and what the finder learned about the host (spec PM6.13, PM6.14).
//!
//! pzr:ext D1595 the Windows build of the finder knows it runs under Wine or Proton and carries the host user, so it can search the host's Linux Steam folders; the stock has no such finder

use crate::host_user::{HostUser, HostUserFailure};

/// The variables Proton sets for a game (spec PM6.13): a value of this kind in the environment of a Wine process means Proton.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtonVariables {
	/// `STEAM_COMPAT_DATA_PATH`: the game's prefix folder, a Linux path.
	pub data_path: String,
	/// `SteamAppId`, as Steam gave it. Shown, never used to decide.
	pub app_id: Option<String>,
	/// `STEAM_COMPAT_CLIENT_INSTALL_PATH`: Steam's own statement of its root folder, a Linux path.
	pub client_install_path: Option<String>,
}

/// What the finder knows of the host when the program runs under Wine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WineHost {
	/// `WINEPREFIX` as a Linux path, when the process has it.
	pub prefix: Option<String>,
	/// The host user read from the host's own files, or the one named reason it could not be (PM6.15, PM6.16).
	pub user: Result<HostUser, HostUserFailure>,
}

/// No Wine, Wine, or Wine run by Proton.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WineCase {
	None,
	Wine(WineHost),
	Proton {
		host: WineHost,
		variables: ProtonVariables,
	},
}

impl WineCase {
	/// What the host showed, when the program runs under Wine or Proton.
	pub fn host(&self) -> Option<&WineHost> {
		match self {
			Self::None => None,
			Self::Wine(host) | Self::Proton { host, .. } => Some(host),
		}
	}

	/// The Proton variables, under Proton only.
	pub fn proton(&self) -> Option<&ProtonVariables> {
		match self {
			Self::Proton { variables, .. } => Some(variables),
			_ => None,
		}
	}

	pub fn is_under_wine(&self) -> bool {
		self.host().is_some()
	}

	/// The host user, when the case is Wine or Proton and the read worked.
	pub fn host_user(&self) -> Option<&HostUser> {
		self.host()?.user.as_ref().ok()
	}

	/// The plain word for the case: `none`, `wine` or `proton`.
	pub fn word(&self) -> &'static str {
		match self {
			Self::None => "none",
			Self::Wine(_) => "wine",
			Self::Proton { .. } => "proton",
		}
	}
}
