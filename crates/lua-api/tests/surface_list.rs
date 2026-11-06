//! The surface list: reading and writing the prepared text file, and an install into a VM of a small invented list,
//! checked through what Lua code sees (the game's real names are never needed here; the real list is data read at
//! run time and absent from a fresh checkout).

use std::cell::RefCell;
use std::rc::Rc;

use pz_lua::{LogEntry, LogKind, Lua, LuaOptions};
use pz_lua_api::{BootReport, SurfaceList, install_surface, probe};

/// A list with: a class with a global table, a constructor, a static, constants and a nested class; an alias; a class
/// reached only through a value; two global functions; an event; a signature.
const LIST: &str = "pz-lua-api surface v1
class\tdemo.Box\ttable\t__index\tBox\tgetClass,size,weight
class\tdemo.Box$Lid\ttable\t__index\tLid\topen
class\tdemo.Hidden\ttable\t__index\t\treveal
class\tdemo.Twin\ttable\t__index\tTwin,TwinAlias\ttwice
table\tBox\tdemo.Box\tLid:classtable,MAX:number,NAME:string,class:userdata,make:function,new:function,ON:boolean,SIZES:userdata-int
table\tBox.Lid\tdemo.Box$Lid\tclass:userdata,new:function
table\tLid\tdemo.Box$Lid\tclass:userdata,new:function
table\tTwin\tdemo.Twin\tclass:userdata
table\tTwinAlias\tdemo.Twin\tclass:userdata
function\tcountBoxes\tjava
function\tmix\tjava-overloaded
function\tdefinedByLua\tlua
event\tOnBoxOpened
callback\tdemo.hook
signature\tdemo.Box\t0\tint\tweight\tint,String
";

fn lua_with_log() -> (Lua, Rc<RefCell<Vec<LogEntry>>>) {
	let lua = Lua::new(LuaOptions::default()).unwrap();
	let log = Rc::new(RefCell::new(Vec::new()));
	let sink = log.clone();
	lua.set_logger(move |entry| sink.borrow_mut().push(entry.clone()));
	(lua, log)
}

fn install() -> (Lua, Rc<RefCell<Vec<LogEntry>>>, pz_lua_api::Installed) {
	let (lua, log) = lua_with_log();
	let surface = SurfaceList::parse(LIST).unwrap();
	let installed = install_surface(&lua, &surface).unwrap();
	(lua, log, installed)
}

fn text(lua: &Lua, chunk: &str) -> String {
	lua.eval(chunk, "=t").unwrap()[0].as_text().unwrap()
}

#[test]
fn the_text_file_reads_back_to_the_same_list() {
	let list = SurfaceList::parse(LIST).unwrap();
	assert_eq!(list.classes.len(), 4);
	assert_eq!(list.class_tables.len(), 5);
	assert_eq!(list.callbacks, vec!["demo.hook".to_string()]);
	assert_eq!(list.signatures[0].params, vec!["int", "String"]);
	assert_eq!(SurfaceList::parse(&list.to_text()).unwrap(), list);
}

#[test]
fn a_bad_file_names_its_line() {
	let error = SurfaceList::parse("pz-lua-api surface v1\nevent\ta\nclass\tonly\n").unwrap_err();
	assert_eq!(error.line, 3);
	assert!(SurfaceList::parse("something else\n").is_err());
	assert!(SurfaceList::parse("pz-lua-api surface v1\nbogus\tx\n").is_err());
}

#[test]
fn a_missing_file_is_the_empty_list_and_installs_nothing() {
	let missing = std::path::Path::new("/nonexistent/pz-lua-api/surface.txt");
	let list = SurfaceList::read_file_or_empty(missing).unwrap();
	assert_eq!(list, SurfaceList::default());
	let (lua, _log) = lua_with_log();
	let installed = install_surface(&lua, &list).unwrap();
	assert!(installed.classes.is_empty());
	assert_eq!(text(&lua, "return type(Events)"), "table");
	let lines = probe::surface_lines(&lua, &installed, &list, &BootReport::default()).unwrap();
	let api_lines = lines.iter().filter(|l| !l.contains("\"global_function\""));
	assert_eq!(
		api_lines.count(),
		0,
		"no class, class table or event without a list"
	);
}

#[test]
fn classes_get_their_global_tables_and_hookable_method_tables() {
	let (lua, _log, installed) = install();
	assert_eq!(installed.classes.len(), 4);
	assert_eq!(
		text(&lua, "return type(Box.make) .. type(Box.new)"),
		"functionfunction"
	);
	assert_eq!(text(&lua, "return type(Box.class)"), "userdata");
	// Numbers, text and booleans are constants; a Java-value constant is a userdata that prints as a zero for a number type.
	assert_eq!(
		text(
			&lua,
			"return type(Box.MAX) .. type(Box.NAME) .. type(Box.ON)"
		),
		"numberstringboolean"
	);
	assert_eq!(
		text(&lua, "return type(Box.SIZES) .. tostring(Box.SIZES)"),
		"userdata0"
	);
	// The method table is an ordinary table a mod can read.
	let names = text(
		&lua,
		"local t = {} for k in pairs(__classmetatables[Box.class].__index) do t[#t+1] = k end \
		 table.sort(t) return table.concat(t, ',')",
	);
	assert_eq!(names, "getClass,size,weight");
}

#[test]
fn a_nested_class_table_sits_in_its_outer_table_and_aliases_share_a_table() {
	let (lua, _log, installed) = install();
	assert_eq!(installed.unplaced_nested_tables, 0);
	assert_eq!(text(&lua, "return tostring(Box.Lid == Lid)"), "true");
	assert_eq!(text(&lua, "return tostring(Twin == TwinAlias)"), "true");
}

#[test]
fn a_class_with_no_global_name_has_no_global() {
	let (lua, _log, installed) = install();
	assert!(
		installed
			.classes
			.iter()
			.any(|c| c.long_name == "demo.Hidden")
	);
	assert_eq!(
		text(&lua, "return type(Hidden) .. type(_G['demo.Hidden'])"),
		"nilnil"
	);
	assert_eq!(
		text(&lua, "return type(__classmetatables[Twin.class])"),
		"table"
	);
}

#[test]
fn global_functions_that_belong_to_the_engine_exist_and_lua_defined_ones_do_not() {
	let (lua, _log, installed) = install();
	assert_eq!(
		text(&lua, "return type(countBoxes) .. type(mix)"),
		"functionfunction"
	);
	assert_eq!(text(&lua, "return type(definedByLua)"), "nil");
	assert_eq!(installed.global_functions.len(), 2);
	assert_eq!(text(&lua, "return type(Events.OnBoxOpened)"), "table");
	assert_eq!(installed.event_count, 1);
}

#[test]
fn a_placeholder_logs_that_it_is_not_implemented_and_returns_nothing() {
	let (lua, log, _installed) = install();
	let out = lua.eval("return countBoxes(1, 2, 3)", "=t").unwrap();
	assert!(out.is_empty());
	let log = log.borrow();
	assert_eq!(log[0].kind, LogKind::Exception);
	assert!(log[0].message.contains("countBoxes is not implemented yet"));
}

#[test]
fn a_method_with_a_listed_signature_checks_its_arguments_like_the_original() {
	let (lua, log, _installed) = install();
	let bits = pz_lua::HandleBits {
		raw: 1 << 32 | 1,
		kind: 0,
	};
	let object = lua.make_object(bits, "Box").unwrap();
	lua.globals().set_str("b", &object).unwrap();
	// `weight(int, String)` is listed, so one argument is the wrong count.
	let error = lua.exec("b:weight(1)", "=t").unwrap_err();
	assert!(
		error.message().contains("expected 2 arguments, got 1"),
		"{error}"
	);
	// With the right shape the placeholder runs: no values, one log entry.
	assert!(
		lua.eval("return b:weight(1, 'x')", "=t")
			.unwrap()
			.is_empty()
	);
	assert!(
		log.borrow()
			.iter()
			.any(|e| e.message.contains("Box.weight is not implemented yet"))
	);
	// `size` has no listed shape: it takes anything.
	assert!(lua.eval("return b:size(1, 2, 3)", "=t").unwrap().is_empty());
}

#[test]
fn a_constructor_with_no_implementation_is_a_lua_error() {
	let (lua, _log, _installed) = install();
	let raised = lua.exec("Box.new()", "=t").unwrap_err();
	assert!(
		raised.message().contains("Box.new is not implemented yet"),
		"{raised}"
	);
}

#[test]
fn the_probe_reads_back_what_the_vm_holds() {
	let (lua, _log, installed) = install();
	let surface = SurfaceList::parse(LIST).unwrap();
	let lines = probe::surface_lines(&lua, &installed, &surface, &BootReport::default()).unwrap();
	let has = |needle: &str| lines.iter().any(|l| l.contains(needle));
	assert!(has(
		"\"kind\":\"class\",\"class\":\"demo.Box\",\"index_type\":\"table\""
	));
	assert!(has("\"methods\":[\"getClass\",\"size\",\"weight\"]"));
	assert!(has("\"kind\":\"classtable\",\"path\":\"Box.Lid\""));
	assert!(has("\"kind\":\"event\",\"name\":\"OnBoxOpened\""));
	assert!(has(
		"\"kind\":\"global_function\",\"name\":\"countBoxes\",\"origin\":\"java\""
	));
	assert!(has("\"name\":\"mix\",\"origin\":\"java-overloaded\""));
	let boot = probe::boot_global_lines(&lua, &installed, &surface).unwrap();
	assert!(
		boot.iter()
			.any(|l| l.contains("\"name\":\"Box\",\"type\":\"table\"")
				&& l.contains("\"class\":\"demo.Box\""))
	);
	assert!(
		boot.iter()
			.any(|l| l.contains("\"kind\":\"callback\",\"name\":\"demo.hook\",\"type\":\"nil\""))
	);
}

#[test]
fn every_event_has_placeholder_add_and_remove_functions() {
	let (lua, log, _installed) = install();
	assert_eq!(
		text(
			&lua,
			"return type(Events.OnBoxOpened.Add) .. type(Events.OnBoxOpened.Remove)"
		),
		"functionfunction"
	);
	// The functions are not left behind as globals.
	assert_eq!(
		text(&lua, "return type(_G['Events.OnBoxOpened.Add'])"),
		"nil"
	);
	lua.exec("Events.OnBoxOpened.Add(function() end)", "=t")
		.unwrap();
	let logged = log.borrow();
	assert!(
		logged
			.iter()
			.any(|e| e.message == "Events.OnBoxOpened.Add is not implemented yet"),
		"{logged:?}"
	);
}

#[test]
fn a_library_name_the_vm_lacks_gets_a_placeholder_and_one_it_has_is_left_alone() {
	let list = SurfaceList::parse(
        "pz-lua-api surface v1\nfunction\tnewrandom\tlibrary:RandomLib\nfunction\ttostring\tlibrary:BaseLib\n",
    )
    .unwrap();
	let (lua, log) = lua_with_log();
	install_surface(&lua, &list).unwrap();
	assert_eq!(text(&lua, "return type(newrandom)"), "function");
	assert_eq!(text(&lua, "return tostring(12)"), "12");
	lua.exec("newrandom()", "=t").unwrap();
	assert!(
		log.borrow()
			.iter()
			.any(|e| e.message == "newrandom is not implemented yet")
	);
}

#[test]
fn lua_function_and_table_parameters_accept_lua_values() {
	let list = SurfaceList::parse(
        "pz-lua-api surface v1\nclass\tdemo.Hooks\ttable\t__index\tHooks\t\ntable\tHooks\tdemo.Hooks\tclass:userdata,register:function\nsignature\tdemo.Hooks\t1\tvoid\tregister\tString,LuaClosure,KahluaTable\n",
    )
    .unwrap();
	let (lua, log) = lua_with_log();
	install_surface(&lua, &list).unwrap();
	lua.exec("Hooks.register('x', function() end, {})", "=t")
		.unwrap();
	let logged = log.borrow();
	// The call reached the placeholder body (an engine failure), so the argument types were accepted.
	assert!(
		logged
			.iter()
			.all(|e| e.message == "Hooks.register is not implemented yet"),
		"{logged:?}"
	);
	assert_eq!(logged.len(), 1);
}
