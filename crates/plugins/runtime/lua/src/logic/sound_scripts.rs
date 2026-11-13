//! The sound table of the client from the install's sound scripts: what each sound name plays, for `playUISound` and the emitters.
//!
//! The scripts of the folder `media/scripts/generated/sounds/` hold every sound the interface plays (spec/audio/ui.md UA12); they are read with the
//! sound script reader of `pz-data-presentation` and turned into the table `pz-audio` plays from. The whole script set is not read: a client that
//! shows the menu needs the sound scripts only.

use std::path::Path;

use pz_audio::{SoundClip, SoundMaster, SoundScript, SoundTable};
use pz_data::script::{ScriptFile, ScriptSource, ordered_script_files, read_script_texts};
use pz_data_presentation::sound_scripts::{
	SoundCatalog, SoundClip as ScriptClip, SoundReader, SoundScript as ScriptSound,
};

/// The folder of the sound scripts below `media/scripts`.
const SOUND_SCRIPT_FOLDER: &str = "generated/sounds/";

// pzr:dev D233 only the sound script folder is read for the menu's sound table, not every script file
/// The sound table of the install's base game. A file that cannot be read is skipped; an install with no sound scripts gives an empty table.
pub fn read_install_sound_table(install: &Path) -> SoundTable {
	let sources = [ScriptSource::base_game(install)];
	let files = ordered_script_files(&sources).unwrap_or_default();
	let texts: Vec<(ScriptFile, String)> = files
		.into_iter()
		.filter(|file| file.relative_path.starts_with(SOUND_SCRIPT_FOLDER))
		.filter_map(|file| {
			let bytes = std::fs::read(&file.path).ok()?;
			Some((file, String::from_utf8_lossy(&bytes).into_owned()))
		})
		.collect();
	let mut reader = SoundReader::default();
	read_script_texts(&texts, |module, origin| reader.read_module(module, origin));
	sound_table_of(&reader.finish())
}

/// The table `pz-audio` plays from, made from the sounds of a catalogue in table order.
pub fn sound_table_of(catalogue: &SoundCatalog) -> SoundTable {
	let mut table = SoundTable::new();
	for script in catalogue.table() {
		table.insert(play_script_of(script));
	}
	table
}

fn play_script_of(script: &ScriptSound) -> SoundScript {
	let mut play = SoundScript::new(&script.identity.name);
	play.category.clone_from(&script.category);
	play.looped = script.looped;
	play.master = SoundMaster::from_name(&script.master).unwrap_or(SoundMaster::Primary);
	play.clips = script.clips.iter().map(clip_of).collect();
	play
}

fn clip_of(clip: &ScriptClip) -> SoundClip {
	SoundClip {
		event: clip.event.clone(),
		file: clip.file.clone(),
		volume: clip.volume,
		pitch: clip.pitch,
		distance_min: clip.distance_min,
		distance_max: clip.distance_max,
		stop_immediate: clip.stop_immediate,
	}
}

#[cfg(test)]
mod tests {
	use std::path::PathBuf;

	use super::*;

	fn script_file() -> ScriptFile {
		ScriptFile {
			source_id: "pz-vanilla".to_owned(),
			relative_path: "generated/sounds/sounds_ui.txt".to_owned(),
			path: PathBuf::from("sounds_ui.txt"),
		}
	}

	#[test]
	fn the_table_holds_each_sound_with_its_events_and_master() {
		let text = "module Base { sound UIActivateButton { category = UI, clip { event = UI/Click, } } \
			sound Rain { category = Ambient, master = Ambient, loop = true, clip { event = A/Rain, volume = 0.5, } } \
			sound Silent { category = UI, } }";
		let mut reader = SoundReader::default();
		read_script_texts(&[(script_file(), text.to_owned())], |module, origin| {
			reader.read_module(module, origin);
		});
		let table = sound_table_of(&reader.finish());
		let button = table.get("UIActivateButton").expect("the button sound");
		assert_eq!(button.clips.len(), 1);
		assert_eq!(button.clips[0].event.as_deref(), Some("UI/Click"));
		let rain = table.get("Rain").expect("the rain sound");
		assert_eq!(
			(rain.master, rain.looped, rain.clips[0].volume),
			(SoundMaster::Ambient, true, 0.5)
		);
		assert!(!table.is_known("Silent"), "a sound with no clip is not in the table");
	}
}
