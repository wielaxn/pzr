//! The loader of the sound banks: runs the shipped Lua's `doLoadSoundbanks` once the Lua is booted and reports what it filled.

use pz_lua::{Lua, LuaError, Value};

use crate::support::host::Host;
use crate::support::target::Target;

/// The global Lua function that fills the banks (defined by the shipped Lua, run for the event `OnLoadSoundBanks`).
pub const BANK_LOADER_FUNCTION: &str = "doLoadSoundbanks";

/// What running the loader did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoaderRun {
	/// Whether the loader function existed and was called.
	pub ran: bool,
	/// Voices in the bank afterwards.
	pub voices: usize,
	/// Footstep sets in the bank afterwards.
	pub footsteps: usize,
}

/// Runs the shipped Lua's bank loader with the bank object. Does nothing when the Lua has not defined it (the shipped
/// Lua has not been booted). A Lua error inside the loader is returned; the entries added before it stay.
pub fn run_sound_bank_loader(
	host: &Host,
	lua: &Lua,
) -> Result<LoaderRun, LuaError> {
	let sound = host.sound();
	let loader = lua.globals().get_str(BANK_LOADER_FUNCTION)?;
	let Value::Function(loader) = loader else {
		return Ok(LoaderRun {
			ran: false,
			voices: sound.voice_count(),
			footsteps: sound.footstep_count(),
		});
	};
	let bank = lua.make_object(host.bits_of(Target::SoundBank), "FMODSoundBank")?;
	loader.call(&[bank])?;
	sound.note_bank_load();
	Ok(LoaderRun {
		ran: true,
		voices: sound.voice_count(),
		footsteps: sound.footstep_count(),
	})
}
