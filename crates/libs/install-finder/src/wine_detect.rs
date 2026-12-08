//! Whether the Windows build runs under Wine or Proton, from two signals the caller hands over: whether `ntdll.dll` exports Wine's
//! version function, and the environment variables (spec PM6.12, PM6.13). Pure: the lookup of the export is in `wine_host.rs`.
//!
//! pzr:ext D1595 Wine is told from real Windows by the one export Wine documents for that, Proton by the variable Steam sets for every game; the stock has no such check

use crate::environment::Os;
use crate::file_view::FileView;
use crate::host_user::read_host_user;
use crate::wine_case::{ProtonVariables, WineCase, WineHost};

const PREFIX_VARIABLE: &str = "WINEPREFIX";
const PROTON_DATA_VARIABLE: &str = "STEAM_COMPAT_DATA_PATH";
const PROTON_APP_ID_VARIABLE: &str = "SteamAppId";
const PROTON_CLIENT_VARIABLE: &str = "STEAM_COMPAT_CLIENT_INSTALL_PATH";

/// The case of a machine. Only the Windows build can be under Wine; on Linux and macOS the answer is always `None`, whatever the
/// variables say. Under Wine the host user is read through `view` (PM6.15).
pub fn detect_wine_case(
	view: &dyn FileView,
	os: Os,
	exports_wine_version: bool,
	variable: &dyn Fn(&str) -> Option<String>,
) -> WineCase {
	if os != Os::Windows || !exports_wine_version {
		return WineCase::None;
	}
	let host = WineHost {
		prefix: non_empty(variable, PREFIX_VARIABLE),
		user: read_host_user(view),
	};
	match non_empty(variable, PROTON_DATA_VARIABLE) {
		Some(data_path) => WineCase::Proton {
			host,
			variables: ProtonVariables {
				data_path,
				app_id: non_empty(variable, PROTON_APP_ID_VARIABLE),
				client_install_path: non_empty(variable, PROTON_CLIENT_VARIABLE),
			},
		},
		None => WineCase::Wine(host),
	}
}

fn non_empty(variable: &dyn Fn(&str) -> Option<String>, name: &str) -> Option<String> {
	variable(name).filter(|value| !value.is_empty())
}
