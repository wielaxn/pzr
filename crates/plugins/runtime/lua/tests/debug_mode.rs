//! Debug mode over the Lua host, headless and with no install (tasks DB-2, DB-3 and DB-8 of spec/ui/debug-mode.md DB1 to DB4, DB13, DB30 to DB33, DB81, DB120 to
//! DB131): the flag answers, the classes of the reflection helpers, the helpers, the registry of the 344 options with the debug-only read rule, and the
//! without-`-debug` checks of the normal client that exist in our engine. The expected values are the stock's measured probe lines (`dbg01_options`,
//! `dbg03_reflect`).

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_api::SurfaceList;
use pz_lua_api::{
	HostApi,
	sim_api::{CellLayout, OptionBook, SimApi, SimInputs},
};
use pz_lua_classes::support::client::SharedClient;

/// A client Lua VM over an empty world, in debug mode or not, with no list of the install's classes.
struct Client {
	lua: Lua,
	client: SharedClient,
}

fn client(
	debug_mode: bool,
	cache: Option<PathBuf>,
) -> Client {
	let world = Rc::new(RefCell::new(CharacterHost::new(1, HostSetup::default())));
	let inputs = SimInputs {
		options: OptionBook::default(),
		professions: Vec::new(),
		cell: CellLayout {
			room_from: (0, 0),
			room_to: (0, 0),
		},
	};
	let lua = Lua::new(LuaOptions::default()).expect("the VM starts");
	let api = SimApi::new(world, inputs);
	let host = HostApi::for_client(api.host().client().clone()).over_world_locations(api.host());
	let state = host.client().clone();
	state.debug.set_mode(debug_mode);
	state.cache_dir.replace(cache.clone());
	state.debug.read_start_files(cache.as_deref());
	api.install(&lua, &SurfaceList::default()).expect("the API installs");
	host.install_globals(&lua).expect("the globals install");
	Client {
		lua,
		client: state,
	}
}

impl Client {
	fn run(
		&self,
		source: &str,
	) -> Vec<Value> {
		self.lua.eval(source, "=debug").unwrap_or_else(|e| panic!("{e}"))
	}

	fn text(
		&self,
		source: &str,
	) -> String {
		self.run(source)
			.first()
			.and_then(Value::as_text)
			.unwrap_or_else(|| panic!("no text from {source}"))
	}

	fn number(
		&self,
		source: &str,
	) -> f64 {
		self.run(source)
			.first()
			.and_then(Value::as_number)
			.unwrap_or_else(|| panic!("no number from {source}"))
	}
}

fn scratch(name: &str) -> PathBuf {
	let folder = std::env::temp_dir().join(format!("pz-debug-mode-{name}-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&folder);
	std::fs::create_dir_all(&folder).unwrap();
	folder
}

#[test]
fn the_three_flags_answer_the_mode_of_the_process_and_nothing_in_lua_changes_it() {
	for (debug, expected) in [(false, "false,false,false"), (true, "true,true,true")] {
		let c = client(debug, None);
		assert_eq!(
			c.text("return tostring(getDebug()) .. ',' .. tostring(isDebugEnabled()) .. ',' .. tostring(getCore():getDebug())"),
			expected
		);
		c.run("getCore():ResetLua('default', 'Force')");
		assert_eq!(
			c.text("return tostring(getDebug())"),
			debug.to_string(),
			"a reset keeps the mode (DB4)"
		);
	}
}

#[test]
fn the_reflection_classes_exist_only_in_debug_mode_and_the_framework_is_absent() {
	let normal = client(false, None);
	assert_eq!(
		normal.text(
			"return type(Field) .. ',' .. type(Method) .. ',' .. type(pzr) .. ',' .. type(PzrFont)"
		),
		"nil,nil,nil,nil"
	);
	let debug = client(true, None);
	assert_eq!(debug.text("return type(Field) .. ',' .. type(Method)"), "table,table");
}

#[test]
fn without_the_flag_the_helpers_give_no_value_and_the_error_is_counted() {
	let c = client(false, None);
	let values = c.run("local o = getDebugOptions() return getNumClassFunctions(o), getClassFunction(o, 0), getNumClassFields(o), getClassField(o, 0)");
	assert!(values.iter().all(Value::is_nil), "{values:?}");
	assert_eq!(c.client.debug.error_count(), 4);
	assert_eq!(c.text("local m = getClassFunction(getDebugOptions(), 0) local ok, err = pcall(function() return m:getName() end) return tostring(ok)"), "false");
}

#[test]
fn in_debug_mode_the_helpers_list_the_methods_of_our_objects() {
	let c = client(true, None);
	assert!(c.number("return getNumClassFunctions(getDebugOptions())") >= 10.0);
	assert_eq!(c.number("return getNumClassFields(getDebugOptions())"), 0.0);
	assert!(c.text("return getClassFunction(getDebugOptions(), 0):getName()").len() > 2);
	let text = c.text("local o = getDebugOptions() for i = 0, getNumClassFunctions(o) - 1 do local m = getClassFunction(o, i) if m:getName() == 'getOptionCount' then return tostring(m) end end");
	assert_eq!(text, "public int DebugOptions.getOptionCount()");
	assert_eq!(c.number("local o = getDebugOptions() for i = 0, getNumClassFunctions(o) - 1 do local m = getClassFunction(o, i) if m:getName() == 'setBoolean' then return getMethodParameterCount(m) end end"), 2.0);
	assert_eq!(c.text("return getClassSimpleName(getDebugOptions())"), "DebugOptions");
	assert!(
		c.run("return getClassFunction(getDebugOptions(), 100000)").is_empty(),
		"out of range gives nothing"
	);
	assert!(c.run("return getClassFunction(getDebugOptions(), -1)").is_empty());
	assert!(
		c.run("return getNumClassFunctions('abc')").is_empty(),
		"a Lua string is no engine object here"
	);
}

#[test]
fn the_registry_has_344_options_in_the_stocks_order_and_a_name_for_each() {
	let c = client(false, None);
	assert_eq!(c.number("return getDebugOptions():getOptionCount()"), 344.0);
	assert_eq!(c.text("local o = getDebugOptions() return o:getOptionByIndex(0):getName() .. ',' .. o:getOptionByIndex(343):getName() .. ',' .. o:getName()"), "Asset.SlowLoad,Statistics.DisplayAllDebugStats,DebugOptions");
	assert!(
		c.run("return getDebugOptions():getOptionByIndex(349)").is_empty(),
		"an index out of range gives no value"
	);
	assert!(
		c.run("return getDebugOptions():getOptionByName('No.Such.Option')")
			.first()
			.is_some_and(Value::is_nil)
	);
	assert_eq!(c.text("return tostring(getDebugOptions():getBoolean('No.Such.Option'))"), "false");
	assert!(c.run("return getDebugOptions():setBoolean('No.Such.Option', true)").is_empty());
}

/// The probe's loop: every option set to the opposite of its default, read back.
const KEEP_COUNT: &str = "local o = getDebugOptions() local kept = 0 for i = 0, o:getOptionCount() - 1 do local opt = o:getOptionByIndex(i) \
	opt:setValue(not opt:getDefaultValue()) if opt:getValue() == (not opt:getDefaultValue()) then kept = kept + 1 end end return kept";

#[test]
fn the_debug_only_rule_263_options_read_their_default_without_the_flag_and_all_344_keep_with_it() {
	assert_eq!(client(false, None).number(KEEP_COUNT), 81.0);
	assert_eq!(client(true, None).number(KEEP_COUNT), 344.0);
}

#[test]
fn the_probe_lines_of_the_stock_hold_in_both_modes() {
	// #5 to #18 of dbg01_options: set Cutaway false and read it back (the stock: true without the flag, false with it), the lighting option, the tooltip.
	for (debug, cutaway) in [(false, "true"), (true, "false")] {
		let c = client(debug, None);
		assert_eq!(
			c.text("local o = getDebugOptions() o:setBoolean('Terrain.RenderTiles.Cutaway', false) return tostring(o:getBoolean('Terrain.RenderTiles.Cutaway'))"),
			cutaway
		);
		assert_eq!(c.text("local o = getDebugOptions() o:setBoolean('Lighting.Render', true) return tostring(o:getBoolean('Lighting.Render'))"), "true", "not debug-only: it keeps the value in every mode");
		let option = "getDebugOptions():getOptionByName('Terrain.RenderTiles.Cutaway')";
		assert_eq!(c.text(&format!("local p = {option} return p:getTooltip() .. p:getValueAsString() .. p:getValueAsLuaString() .. p:getType()")), "truetruetrueboolean");
		assert_eq!(
			c.text(&format!(
				"local p = {option} return tostring(p:isDebugOnly()) .. tostring(p:getDefaultValue())"
			)),
			"truetrue"
		);
	}
}

#[test]
fn a_change_callback_is_called_when_the_value_changes_and_the_slow_motion_options_multiply() {
	let c = client(true, None);
	c.run("SEEN = 0 getDebugOptions():getOptionByName('Terrain.RenderTiles.Cutaway'):setOnChangeCallback(function() SEEN = SEEN + 1 end)");
	c.run("local o = getDebugOptions() o:setBoolean('Terrain.RenderTiles.Cutaway', false) o:setBoolean('Terrain.RenderTiles.Cutaway', false) o:setBoolean('Terrain.RenderTiles.Cutaway', true)");
	assert_eq!(c.number("return SEEN"), 2.0);
	assert_eq!(c.number("return getDebugOptions():getSlowMotionMultiplier()"), 1.0);
	c.run("local o = getDebugOptions() o:setBoolean('GameTime.Speed.Half', true) o:setBoolean('GameTime.Speed.Quarter', true) o:setBoolean('GameTime.Speed.Eighth', true)");
	assert_eq!(c.number("return getDebugOptions():getSlowMotionMultiplier()"), 1.0 / 64.0);
}

#[test]
fn save_writes_the_stocks_file_and_a_new_client_reads_it_back_at_the_start() {
	let cache = scratch("ini");
	let c = client(true, Some(cache.clone()));
	c.run(
		"getDebugOptions():setBoolean('Terrain.RenderTiles.Cutaway', false) getDebugOptions():save()",
	);
	let text =
		std::fs::read_to_string(cache.join("debug-options.ini")).expect("the file was written");
	assert!(text.starts_with("Version=1\n# false\nAsset.SlowLoad=false\n\n"));
	assert!(text.contains("# true\nTerrain.RenderTiles.Cutaway=false\n"));
	// a new client reads it at the start and writes the list of the options
	let again = client(true, Some(cache.clone()));
	assert_eq!(
		again.text("return tostring(getDebugOptions():getBoolean('Terrain.RenderTiles.Cutaway'))"),
		"false"
	);
	let list = std::fs::read_to_string(cache.join("messaging").join("DebugOptions_list.xml"))
		.expect("the list");
	assert!(
		list.contains("<name>Terrain.RenderTiles.Cutaway</name>\n        <value>false</value>")
	);
	// without the flag the stored value of a debug-only option has no effect (DB31)
	let normal = client(false, Some(cache));
	assert_eq!(
		normal.text("return tostring(getDebugOptions():getBoolean('Terrain.RenderTiles.Cutaway'))"),
		"true"
	);
}
