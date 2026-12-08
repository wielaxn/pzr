//! What the finder needs to know about the machine besides its files: the operating system, the user's home folder and, on Windows,
//! the two registry values Steam writes, and under Wine or Proton what the host showed. A value, so a test describes any machine.

use std::path::PathBuf;

use crate::file_view::{DiskFiles, FileView};
use crate::path_spelling::linux_to_windows;
use crate::wine_case::WineCase;
use crate::wine_detect::detect_wine_case;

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
	/// Whether the program runs under Wine or Proton and what the host showed (spec PM6.14).
	pub wine: WineCase,
}

impl Environment {
	/// A machine with no Wine: the system, the home folder and the registry values as they are.
	pub fn native(os: Os, home: Option<PathBuf>, registry: RegistryValues) -> Self {
		Self {
			os,
			home,
			registry,
			wine: WineCase::None,
		}
	}

	/// A Windows build that runs under Wine or Proton (spec PM6.14): the registry is not read, the Windows profile is not a source,
	/// and `home` is the host's home in the `Z:` spelling, or none when the host user could not be read.
	// pzr:ext D1595 under Wine the home is the host user's, read from the host, not the Windows profile
	pub fn under_wine(wine: WineCase) -> Self {
		let home = wine
			.host_user()
			.and_then(|user| linux_to_windows(&user.home).ok())
			.map(PathBuf::from);
		Self {
			os: Os::Windows,
			home,
			registry: RegistryValues::default(),
			wine,
		}
	}

	/// The machine this program runs on: the registry is read on Windows only (and not under Wine), read only.
	pub fn current() -> Self {
		Self::current_on(&DiskFiles)
	}

	/// As [`Environment::current`], with the host user read through `view` when the program runs under Wine.
	pub fn current_on(view: &dyn FileView) -> Self {
		let os = current_os();
		let wine = current_wine_case(view, os);
		if wine.is_under_wine() {
			return Self::under_wine(wine);
		}
		let home_variable = if os == Os::Windows {
			"USERPROFILE"
		} else {
			"HOME"
		};
		Self::native(
			os,
			std::env::var_os(home_variable).map(PathBuf::from),
			current_registry_values(),
		)
	}
}

fn current_wine_case(view: &dyn FileView, os: Os) -> WineCase {
	let variable = |name: &str| std::env::var(name).ok();
	detect_wine_case(view, os, current_exports_wine_version(), &variable)
}

#[cfg(windows)]
fn current_exports_wine_version() -> bool {
	crate::wine_host::exports_wine_version()
}

#[cfg(not(windows))]
fn current_exports_wine_version() -> bool {
	false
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
