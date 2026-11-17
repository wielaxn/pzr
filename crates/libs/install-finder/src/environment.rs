//! What the finder needs to know about the machine besides its files: the operating system, the user's home folder and, on Windows,
//! the two registry values Steam writes. A value, so a test describes any machine.

use std::path::PathBuf;

/// The operating systems whose Steam folders are known (spec PM6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
	Windows,
	Linux,
	MacOs,
}

/// The two registry values of Steam's install, as text; `None` when the key or value is missing or the machine is not Windows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegistryValues {
	/// `HKEY_CURRENT_USER\Software\Valve\Steam`, value `SteamPath` (forward slashes).
	pub steam_path: Option<String>,
	/// `HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Valve\Steam`, value `InstallPath`.
	pub install_path: Option<String>,
}

/// The machine as the finder sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Environment {
	pub os: Os,
	/// The user's home folder (`HOME`, or `USERPROFILE` on Windows).
	pub home: Option<PathBuf>,
	pub registry: RegistryValues,
}

impl Environment {
	/// The machine this program runs on: the registry is read on Windows only, read only.
	pub fn current() -> Self {
		let os = current_os();
		let home_variable = if os == Os::Windows {
			"USERPROFILE"
		} else {
			"HOME"
		};
		Self {
			os,
			home: std::env::var_os(home_variable).map(PathBuf::from),
			registry: current_registry_values(),
		}
	}
}

fn current_os() -> Os {
	if cfg!(windows) {
		Os::Windows
	} else if cfg!(target_os = "macos") {
		Os::MacOs
	} else {
		Os::Linux
	}
}

#[cfg(windows)]
fn current_registry_values() -> RegistryValues {
	crate::registry::read_steam_values()
}

#[cfg(not(windows))]
fn current_registry_values() -> RegistryValues {
	RegistryValues::default()
}
