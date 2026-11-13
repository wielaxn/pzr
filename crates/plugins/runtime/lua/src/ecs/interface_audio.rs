//! The sound of the interface host: the audio backend the settings ask for, shared with the interface's Lua so a hover or a click in the menu
//! makes the stock's sounds (spec/audio/ui.md), and the per-frame step that follows the Lua's handlers. The menu window and the probes that
//! run the oracle's scenario scripts on the client role of the host both use it.
//!
//! `-nosound` (`audio.mode=nosound`) and `PZR_AUDIO` choose the backend as for every start of the client; with the mode `off` the backend is
//! the silent one and everything below still runs.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use pz_audio::{AudioDevice, SoundBackend, SoundTable, UserVolumes, start_audio_parts};
use pz_lua_classes::support::sound::SharedBackend;

use super::shared_sound_backend::SharedSoundBackend;
use crate::logic::sound_scripts::read_install_sound_table;
use pz_options::SoundOptions;

/// The audio of the interface host: the device that steps and shuts the backend, and the handle the Lua plays through.
pub struct InterfaceAudio {
	device: AudioDevice,
	shared: SharedSoundBackend,
	music_started: bool,
	last_frame: Option<Instant>,
	table: SoundTable,
}

impl InterfaceAudio {
	/// Starts the backend the settings and `PZR_AUDIO` ask for, reads the sound scripts of the install, and sets the four volume handles from the
	/// client's sound options (spec/audio/ui.md UA3).
	pub fn start(
		settings_file: Option<&Path>,
		pairs: &[String],
		install: &Path,
		sound_options: &SoundOptions,
	) -> Result<InterfaceAudio, String> {
		let (backend, report) = start_audio_parts(settings_file, pairs, install)?;
		let shared = SharedSoundBackend::new(backend);
		let mut device = shared.audio_device(report);
		UserVolumes::from_sound_options(sound_options).apply_to_device(&mut device);
		Ok(InterfaceAudio {
			device,
			shared,
			music_started: false,
			last_frame: None,
			table: read_install_sound_table(install),
		})
	}

	/// The backend as the Lua's sound classes share it.
	pub fn lua_backend(&self) -> SharedBackend {
		let backend: Rc<RefCell<dyn SoundBackend>> = Rc::new(RefCell::new(self.shared.clone()));
		backend
	}

	/// The sound table the Lua plays from.
	pub fn sound_table(&self) -> SoundTable {
		self.table.clone()
	}

	/// The step after one frame of the interface: the music starts at the first one (spec/audio/ui.md UA4), then the backend gets the frame's
	/// time, which lets it read its sounds' states, release the ones that stopped and run the mixer's update.
	pub fn frame(&mut self) {
		let now = Instant::now();
		let elapsed = self.last_frame.map_or(Duration::ZERO, |last| now.duration_since(last));
		self.last_frame = Some(now);
		if !self.music_started {
			self.music_started = true;
			self.device.start_music();
		}
		self.device.update(u32::try_from(elapsed.as_millis()).unwrap_or(u32::MAX));
	}

	/// Writes a scenario step into the call trace, when one runs.
	pub fn trace_mark(
		&mut self,
		name: &str,
		game_frame: u64,
	) {
		if let Some(backend) = self.device.backend() {
			backend.trace_mark(name, game_frame);
		}
	}

	/// The device, for the report at the end of a run.
	pub fn device(&self) -> &AudioDevice {
		&self.device
	}
}
