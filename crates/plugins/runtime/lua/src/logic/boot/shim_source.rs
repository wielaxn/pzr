//! The project's own Lua that runs at boot (our own code, written from the measured library lists and the load rules;
//! nothing from the game's Lua). The text lives in `crates/lua-api/lua/*.lua` and is compiled in; the files start with
//! the engine-script marker line, which [`engine_script`] drops so that line numbers in messages stay those of the text.

use pz_lua::engine_script;

/// The library-surface shim: makes the VM's standard library look like the game's. Runs after the game's `stdlib.lua`
/// and before any other Lua.
pub(super) const LIBRARY_SHIM: &str = engine_script(include_str!("../../../lua/library_shim.lua"));

/// The `os` library's time functions as Lua text. Spec: spec/lua-vm/os-time-date.md, rules T1 to T13. Runs right after
/// the library shim, which has already removed the other `os` members (T1). Replaces `os.time` and `os.date` and keeps
/// `os.difftime`.
///
/// Layout of the chunk, top to bottom: error helpers; number conversions; the two calendars (Julian before the cutover
/// day, Gregorian from it); milliseconds to calendar fields and back; the `os.date` conversions; the three functions.
pub(super) const TIME_LIBRARY_SHIM: &str =
	engine_script(include_str!("../../../lua/time_library.lua"));

/// The loader chunk: the `require` rules and the file runner used by the boot sequence.
pub(super) const LOADER_CHUNK: &str = engine_script(include_str!("../../../lua/boot_loader.lua"));

/// A chunk that returns a function listing the names of the global functions that are Lua closures. This is how the
/// surface measurement told Lua-defined functions from engine ones (spec/lua-api/surface.md, G1). Functions of the
/// engine's own rules chunk (`pcall`, `error`) are engine functions in the original and are left out. The text
/// `ENGINE_CHUNK_NAME` in it stands for the name of that chunk.
pub(super) const LIST_LUA_FUNCTIONS: &str =
	engine_script(include_str!("../../../lua/list_script_functions.lua"));
