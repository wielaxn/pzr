//! The functions the client puts in the tables the engine makes (the holders of the API list), where a placeholder stood before: the list of record devices
//! of the voice table (spec/ui/options.md O7: the stored device is found in it), which is empty here.

use pz_lua::{Lua, LuaError, Value};

use super::table_helpers::install_table_helpers;

/// The table of the voice functions and the name of its list of record devices.
const VOICE_TABLE: &str = "VoiceManager";
const RECORD_DEVICES: &str = "RecordDevices";

/// Puts the functions into their tables. A table the API list does not make is made.
// pzr:dev D208 no microphone is listed: the list of record devices is empty whatever the machine has
pub fn install_holder_functions(lua: &Lua) -> Result<(), LuaError> {
	install_table_helpers(lua)?;
	let globals = lua.globals();
	let voice = match globals.get_str(VOICE_TABLE)? {
		Value::Table(table) => table,
		_ => {
			let table = lua.create_table();
			globals.set_str(VOICE_TABLE, &Value::Table(table.clone()))?;
			table
		}
	};
	let devices = lua.create_function(|lua, _| Ok(vec![Value::Table(lua.create_table())]));
	voice.set_str(RECORD_DEVICES, &Value::Function(devices))
}
