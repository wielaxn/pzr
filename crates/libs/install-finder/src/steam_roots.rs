//! The Steam root: where Steam keeps its own files (spec PM6.2). Candidates by operating system in the spec's order; the ones that
//! exist are kept, and a link and its target count once.

use std::path::{Path, PathBuf};

use crate::environment::{Environment, Os};
use crate::file_view::FileView;
use crate::path_spelling::linux_to_windows;

/// Steam's folder of games and records, inside a root.
pub const STEAMAPPS_FOLDER: &str = "steamapps";

const WINDOWS_DEFAULT_ROOT: &str = "C:\\Program Files (x86)\\Steam";
const LINUX_HOME_RELATIVE_ROOTS: [&str; 5] = [
	".local/share/Steam",
	".steam/steam",
	".steam/root",
	// unverified: the Flatpak and Snap packages of Steam (spec PM6.2, question pzr.mods.paths.001)
	".var/app/com.valvesoftware.Steam/.local/share/Steam",
	"snap/steam/common/.local/share/Steam",
];
const MACOS_HOME_RELATIVE_ROOT: &str = "Library/Application Support/Steam";

/// The places Steam may live on this machine, in the spec's order, whether or not they exist.
pub fn steam_root_candidates(environment: &Environment) -> Vec<PathBuf> {
	if environment.wine.is_under_wine() {
		return wine_candidates(environment);
	}
	match environment.os {
		Os::Windows => windows_candidates(environment),
		Os::Linux => home_candidates(environment, &LINUX_HOME_RELATIVE_ROOTS),
		Os::MacOs => home_candidates(environment, &[MACOS_HOME_RELATIVE_ROOT]),
	}
}

fn windows_candidates(environment: &Environment) -> Vec<PathBuf> {
	let from_registry = [
		&environment.registry.steam_path,
		&environment.registry.install_path,
	];
	let mut candidates: Vec<PathBuf> = from_registry
		.into_iter()
		.flatten()
		.map(|text| windows_path(text))
		.collect();
	candidates.push(PathBuf::from(WINDOWS_DEFAULT_ROOT));
	candidates
}

/// Under Wine or Proton the host's Linux places, through `Z:` (spec PM6.19): under Proton Steam's own statement of its root first,
/// then the Linux row with the host home. No host user, no candidates: nothing is tried instead.
// pzr:ext D1595 under Wine the Steam folders searched are the host's Linux ones through Z:, not the Windows registry's
fn wine_candidates(environment: &Environment) -> Vec<PathBuf> {
	let Some(user) = environment.wine.host_user() else {
		return Vec::new();
	};
	let proton_root = environment
		.wine
		.proton()
		.and_then(|variables| variables.client_install_path.clone());
	let home_roots = LINUX_HOME_RELATIVE_ROOTS
		.iter()
		.map(|part| format!("{}/{part}", user.home));
	proton_root
		.into_iter()
		.chain(home_roots)
		.filter(|host_path| host_path.starts_with('/'))
		.filter_map(|host_path| linux_to_windows(&host_path).ok())
		.map(PathBuf::from)
		.collect()
}

fn home_candidates(environment: &Environment, relative: &[&str]) -> Vec<PathBuf> {
	let Some(home) = &environment.home else {
		return Vec::new();
	};
	relative.iter().map(|part| home.join(part)).collect()
}

/// A Windows path as text with `\` separators: the registry gives forward slashes for `SteamPath`.
pub fn windows_path(text: &str) -> PathBuf {
	PathBuf::from(text.replace('/', "\\"))
}

/// The candidates that exist and hold a `steamapps` folder, each real folder once, in the spec's order.
pub fn existing_steam_roots(view: &dyn FileView, environment: &Environment) -> Vec<PathBuf> {
	let mut roots = Vec::new();
	let mut seen: Vec<PathBuf> = Vec::new();
	for candidate in steam_root_candidates(environment) {
		if !holds_steamapps(view, &candidate) {
			continue;
		}
		let real = view
			.real_path(&candidate)
			.unwrap_or_else(|| candidate.clone());
		if seen.contains(&real) {
			continue;
		}
		seen.push(real);
		roots.push(candidate);
	}
	roots
}

fn holds_steamapps(view: &dyn FileView, root: &Path) -> bool {
	view.is_dir(&root.join(STEAMAPPS_FOLDER))
}
