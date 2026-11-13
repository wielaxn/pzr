//! What a frame of the state machine works over: the VM, the client's state, the events, and the sound and boot parts a state calls.

use std::path::Path;

use pz_lua::{Lua, LuaError, Value};
use pz_lua_classes::sim_api::SimApi;
use pz_lua_classes::support::client::ClientState;
use pz_lua_classes::support::sound::SoundHost;

use crate::logic::boot::Runner;
use crate::logic::host::{EventError, EventRegistry};

/// The parts of the host a frame reads and changes.
pub struct FlowContext<'a> {
	pub lua: &'a Lua,
	pub client: &'a ClientState,
	pub events: &'a EventRegistry,
	/// The sim API that holds the sound state; none for a host without sound.
	pub api: Option<&'a SimApi>,
	/// The runner of the Lua files, for the server folder run at the start of loading.
	pub runner: Option<&'a Runner>,
	pub install: &'a Path,
}

impl FlowContext<'_> {
	/// The sound state of the client's Lua.
	pub fn sound(&self) -> Option<&SoundHost> {
		self.api.map(SimApi::sound)
	}

	/// The option `musicVolume`, which the title screen's departure puts the music volume back to (spec/audio/ui.md UA21).
	pub fn music_volume_option(&self) -> u8 {
		self.client.options.borrow().whole("musicVolume") as u8
	}
}

impl FlowContext<'_> {
	/// Fires an event and notes in the client's not-yet log which event was running; the listeners' errors come back.
	pub fn fire(
		&self,
		name: &str,
		arguments: &[Value],
	) -> Result<Vec<EventError>, LuaError> {
		self.client.not_yet.set_context(name);
		self.events.trigger(name, arguments)
	}
}
