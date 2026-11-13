//! Where the sound banks and the FMOD libraries are inside a game install, and in which order the banks load.

use std::path::{Path, PathBuf};

/// The bank files in the order that works: the strings bank first so event paths resolve
/// (spec/audio/banks-and-events.md F1).
pub const BANK_FILES: [&str; 5] = [
	"ZomboidSound.strings.bank",
	"ZomboidSound.bank",
	"ZomboidSoundMP.bank",
	"ZomboidMusic.bank",
	"radio.bank",
];

/// The banks the game loads when its sound system starts, in the order of the measured start-up: the strings, the music, the main bank and the
/// multiplayer one (spec/audio/ui.md UA1). The radio bank is not loaded.
pub const GAME_BANK_FILES: [&str; 4] =
	["ZomboidSound.strings.bank", "ZomboidMusic.bank", "ZomboidSound.bank", "ZomboidSoundMP.bank"];

/// The folder of the banks inside an install.
const BANKS_FOLDER: &str = "media/sound/banks";

/// The folder of the FMOD libraries inside an install (the default of `audio.fmod_dir`, docs/design/audio.md, section 5).
const NATIVES_FOLDER: &str = "natives";

/// The bank files of an install, in loading order.
pub fn bank_paths(install: &Path) -> Vec<PathBuf> {
	let folder = install.join(BANKS_FOLDER);
	BANK_FILES.iter().map(|name| folder.join(name)).collect()
}

/// The bank files the game loads at start, in loading order.
pub fn game_bank_paths(install: &Path) -> Vec<PathBuf> {
	let folder = install.join(BANKS_FOLDER);
	GAME_BANK_FILES.iter().map(|name| folder.join(name)).collect()
}

/// The folder that holds the FMOD libraries of an install.
pub fn natives_folder(install: &Path) -> PathBuf {
	install.join(NATIVES_FOLDER)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_strings_bank_loads_first_and_every_path_is_inside_the_install() {
		let paths = bank_paths(Path::new("/game"));
		assert_eq!(paths.len(), 5);
		assert!(paths[0].ends_with("media/sound/banks/ZomboidSound.strings.bank"));
		assert!(paths.iter().all(|path| path.starts_with("/game")));
		assert_eq!(natives_folder(Path::new("/game")), Path::new("/game/natives"));
	}

	#[test]
	fn the_game_loads_four_banks_in_the_stocks_order_and_not_the_radio_bank() {
		let names: Vec<String> = game_bank_paths(Path::new("/game"))
			.iter()
			.map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
			.collect();
		assert_eq!(
			names,
			[
				"ZomboidSound.strings.bank",
				"ZomboidMusic.bank",
				"ZomboidSound.bank",
				"ZomboidSoundMP.bank"
			]
		);
	}
}
