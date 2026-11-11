//! The Lua class `zombie.network.ServerSettingsManager`: the settings files of the servers the player hosts or joins, kept in the `Server` folder of the
//! cache (spec/ui/options.md O16). Only the folder is answered so far; the lists of settings belong to the host and join screens.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::ClientState;
use crate::support::client::state_class::StateClass;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.network.ServerSettingsManager";
pub const CLASS_NAME: &str = "ServerSettingsManager";
/// The folder of the server settings in the cache folder (O16).
const SETTINGS_FOLDER: &str = "Server";

pub fn build(host: &Rc<Host>) -> ClassDef {
	StateClass::<ClientState>::new(host.client(), CLASS_NAME, LONG_NAME)
		.method("getSettingsFolder", &[], "String", |c| {
			let cache = c.state.cache_dir.borrow().clone().unwrap_or_default();
			Ok(Return::Text(cache.join(SETTINGS_FOLDER).to_string_lossy().into_owned()))
		})
		.build()
}
