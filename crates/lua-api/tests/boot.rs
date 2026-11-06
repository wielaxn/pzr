//! The boot sequence over a small invented install (a temporary folder of our own files; the game's real Lua is never
//! needed here): load order, `require`, non-fatal errors with a report, and the library surface after the shim.
//! Rules: spec/mods/load-rules.md (L1 to L5), docs/plans/spikes/lua-vm-probe.md ("require", library surface).

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_api::{BootReport, FileOutcome, boot_dedicated_server};

/// A throw-away install folder, removed when dropped.
struct Install {
	root: PathBuf,
}

thread_local! {
	static NEXT: RefCell<u32> = const { RefCell::new(0) };
}

impl Install {
	fn new() -> Install {
		let number = NEXT.with(|n| {
			*n.borrow_mut() += 1;
			*n.borrow()
		});
		let root = std::env::temp_dir().join(format!(
			"pz-lua-api-boot-{}-{number}-{:?}",
			std::process::id(),
			std::thread::current().id()
		));
		let _ = std::fs::remove_dir_all(&root);
		std::fs::create_dir_all(&root).unwrap();
		let install = Install { root };
		install.write("stdlib.lua", "STDLIB_RAN = true");
		install
	}

	fn write(&self, relative: &str, text: &str) {
		let path = self.root.join(relative);
		std::fs::create_dir_all(path.parent().unwrap()).unwrap();
		std::fs::write(path, text).unwrap();
	}

	fn lua(&self, pass: &str, relative: &str, text: &str) {
		self.write(&format!("media/lua/{pass}/{relative}"), text);
	}

	fn path(&self) -> &Path {
		&self.root
	}
}

impl Drop for Install {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.root);
	}
}

fn booted(install: &Install) -> (Lua, BootReport) {
	let lua = Lua::new(LuaOptions::default()).unwrap();
	let report = boot_dedicated_server(&lua, install.path()).unwrap();
	(lua, report)
}

fn global_text(lua: &Lua, chunk: &str) -> String {
	let wrapped = format!("return tostring((function() {chunk} end)())");
	let values = lua.eval(&wrapped, "=check").unwrap();
	values.first().and_then(Value::as_text).unwrap()
}

fn paths(report: &BootReport) -> Vec<&str> {
	report.files.iter().map(|f| f.path.as_str()).collect()
}

#[test]
fn shared_files_run_before_server_files_and_each_folder_in_sorted_order() {
	let install = Install::new();
	install.lua("server", "a.lua", "ORDER = ORDER .. 'server-a,'");
	install.lua("shared", "b.lua", "ORDER = (ORDER or '') .. 'b,'");
	install.lua("shared", "A/z.lua", "ORDER = ORDER .. 'A/z,'");
	install.lua("shared", "a.lua", "ORDER = (ORDER or '') .. 'a,'");
	install.lua("shared", "10.lua", "ORDER = (ORDER or '') .. '10,'");
	install.lua("shared", "9.lua", "ORDER = ORDER .. '9,'");
	install.lua("client", "never.lua", "NEVER = true");
	let (lua, report) = booted(&install);
	assert_eq!(global_text(&lua, "return ORDER"), "10,9,a,A/z,b,server-a,");
	assert_eq!(
		paths(&report),
		[
			"shared/10.lua",
			"shared/9.lua",
			"shared/a.lua",
			"shared/A/z.lua",
			"shared/b.lua",
			"server/a.lua"
		]
	);
	assert_eq!(global_text(&lua, "return tostring(NEVER)"), "nil");
	assert_eq!(global_text(&lua, "return tostring(STDLIB_RAN)"), "true");
}

#[test]
fn a_file_that_fails_is_logged_and_the_pass_goes_on() {
	let install = Install::new();
	install.lua("shared", "1_bad_syntax.lua", "this is not lua");
	install.lua(
		"shared",
		"2_runtime.lua",
		"BEFORE = 1\nlocal t = nil\nt.x = 1\nAFTER = 1",
	);
	install.lua("shared", "3_fine.lua", "FINE = true");
	let (lua, report) = booted(&install);
	assert_eq!(report.files.len(), 3);
	assert!(matches!(
		report.files[0].outcome,
		FileOutcome::SyntaxError(_)
	));
	assert!(matches!(
		report.files[1].outcome,
		FileOutcome::RuntimeError(_)
	));
	assert_eq!(report.files[2].outcome, FileOutcome::Loaded);
	assert_eq!(
		global_text(
			&lua,
			"return tostring(BEFORE) .. tostring(AFTER) .. tostring(FINE)"
		),
		"1niltrue"
	);
	assert_eq!(report.loaded(), 1);
	assert_eq!(report.failed(), 2);
	assert!(report.log[0].starts_with("SEVERE: Error found in LUA file: shared/1_bad_syntax.lua"));
	assert!(report.log[1].starts_with("ERROR: Lua shared/2_runtime.lua> Exception thrown"));
	assert!(report.log[1].contains("attempted index of non-table"));
}

#[test]
fn require_runs_a_file_once_ignores_letter_case_and_continues_after_a_missing_module() {
	let install = Install::new();
	install.lua("shared", "a_user.lua", "require('Lib/Base')\nrequire('lib/base')\nCOUNT = (COUNT or 0)\nlocal r = require('missing/one')\nMISSING = tostring(r)");
	install.lua(
		"shared",
		"Lib/Base.lua",
		"COUNT = (COUNT or 0) + 1\nreturn { name = 'base' }",
	);
	install.lua(
		"server",
		"b.lua",
		"VALUE = require('LIB/BASE').name\nEXT = tostring((require('Lib/Base.lua')))",
	);
	let (lua, report) = booted(&install);
	assert_eq!(global_text(&lua, "return COUNT"), "1");
	assert_eq!(global_text(&lua, "return MISSING"), "nil");
	assert_eq!(global_text(&lua, "return VALUE"), "base");
	assert_eq!(report.missing_modules.len(), 2);
	assert_eq!(report.missing_modules[0].module, "missing/one");
	assert_eq!(report.missing_modules[0].requirer, "shared/a_user.lua");
	assert_eq!(report.missing_modules[1].module, "Lib/Base.lua");
	assert!(
		report
			.log
			.iter()
			.any(|l| l.contains("require(\"missing/one\") failed"))
	);
	// The required file ran inside the requiring one (so it finished first) and is not run again at its own turn.
	assert_eq!(
		paths(&report),
		["shared/Lib/Base.lua", "shared/a_user.lua", "server/b.lua"]
	);
	assert!(report.files[0].via_require);
	assert!(!report.files[1].via_require);
	assert_eq!(report.loaded(), 3);
}

#[test]
fn global_functions_written_in_lua_are_listed_and_engine_ones_are_not() {
	let install = Install::new();
	install.lua(
		"shared",
		"f.lua",
		"function fromShippedLua() end\nlocal function hidden() end\nSOME_TABLE = {}",
	);
	let (lua, report) = booted(&install);
	assert!(
		report
			.lua_defined_functions
			.contains(&"fromShippedLua".to_string())
	);
	assert!(
		!report
			.lua_defined_functions
			.contains(&"require".to_string())
	);
	assert!(!report.lua_defined_functions.contains(&"print".to_string()));
	for engine_function in ["pcall", "error"] {
		assert!(
			!report
				.lua_defined_functions
				.contains(&engine_function.to_string()),
			"{engine_function} is an engine function in the original"
		);
	}
	assert_eq!(global_text(&lua, "return type(fromShippedLua)"), "function");
}

#[test]
fn the_library_surface_is_the_games_not_the_vms() {
	let install = Install::new();
	let (lua, _) = booted(&install);
	for removed in [
		"io", "debug", "package", "module", "bit", "jit", "load", "loadfile", "dofile", "next",
		"xpcall", "gcinfo", "newproxy",
	] {
		assert_eq!(
			global_text(&lua, &format!("return type({removed})")),
			"nil",
			"{removed}"
		);
	}
	for kept in [
		"pairs",
		"ipairs",
		"pcall",
		"loadstring",
		"setfenv",
		"getfenv",
		"unpack",
		"select",
		"require",
	] {
		assert_eq!(
			global_text(&lua, &format!("return type({kept})")),
			"function",
			"{kept}"
		);
	}
	assert_eq!(
		global_text(
			&lua,
			"return type(os.time) .. type(os.clock) .. type(math.random)"
		),
		"functionnilnil"
	);
	assert_eq!(
		global_text(
			&lua,
			"return ('a,b'):split(',')[2] .. tostring(('abc'):contains('b'))"
		),
		"btrue"
	);
}

#[test]
fn a_missing_install_is_an_error_not_a_panic() {
	let lua = Lua::new(LuaOptions::default()).unwrap();
	let nowhere = std::env::temp_dir().join("pz-lua-api-boot-no-such-install");
	assert!(boot_dedicated_server(&lua, &nowhere).is_err());
}

#[test]
fn numbers_have_a_metatable_whose_index_finds_nothing() {
	let install = Install::new();
	let (lua, _) = booted(&install);
	assert_eq!(
		global_text(
			&lua,
			"local n = 5 return type(getmetatable(1)) .. tostring(n.anything) .. tostring((1.5).x)"
		),
		"tablenilnil"
	);
	assert_eq!(global_text(&lua, "return 2 + 3 * 4 .. ''"), "14");
}

#[test]
fn the_game_side_library_members_do_what_their_names_say() {
	let install = Install::new();
	let (lua, _) = booted(&install);
	let answers = global_text(
		&lua,
		"local out = {}
		 local function add(v) out[#out + 1] = tostring(v) end
		 add(math.isBetweenInclusive(5, 1, 5)) add(math.isBetweenInclusive(5, 6, 9)) add(math.isBetweenInclusive(1, 1, 5))
		 add(math.length2sq(3, 4)) add(math.length2(3, 4)) add(math.length2(0, 0))
		 add(math.rangesOverlap(1, 5, 5, 9)) add(math.rangesOverlap(1, 4, 5, 9)) add(math.rangesOverlap(5, 9, 1, 5))
		 add(string.sort('apple', 'banana')) add(string.sort('b', 'a')) add(('a'):sort('b'))
		 add(string.__index == string) add(coroutine.__index == coroutine)
		 return table.concat(out, ' ')",
	);
	assert_eq!(
		answers,
		"true false true 25 5 0 true false true true false true true true"
	);
}

#[test]
fn pcall_keeps_its_four_values_after_the_shim_removed_xpcall_and_debug() {
	let install = Install::new();
	let (lua, _) = booted(&install);
	assert_eq!(
		global_text(
			&lua,
			"local ok, value, trace, exception = pcall(error, 'x')
			 return select('#', pcall(error, 'x')) .. type(exception) .. type(xpcall) .. type(debug)"
		),
		"4userdatanilnil"
	);
}
