//! The world-free API (`HostApi`), the typed Java-value constants, the package tables, the special class metatables and
//! the event registry, on a small invented surface list (the real list is data and absent from a fresh checkout).
//! Expected values are the oracle's measured behaviour (spec/lua-api/boot-values.md).

use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_api::{HostApi, HostRole, SurfaceList, install_surface_with};

const LIST: &str = "pz-lua-api surface v1
class\tdemo.Color\ttable\t__index\tColor\tgetClass,name
class\tinterface demo.Seat\ttable\t__index\tSeat\tsit
class\tdemo.Words\ttable\t__index,len,upper\tWords\t__index,len,upper
class\tdemo.Rows\tfunction\t__index,__len,__metatable,__newindex,new,push\t\t
class\tdemo.TileOverlays\ttable\t__index\tTileOverlays\tgetClass,addOverlays
class\tdemo.BodyLocationGroup\ttable\t__index\tBodyLocationGroup\tgetClass
class\tzombie.globalObjects.SGlobalObjectSystem\ttable\t__index\t\tgetClass
class\tdemo.Systems\ttable\t__index\tSGlobalObjects\tgetClass
table\tColor\tdemo.Color\tRED:userdata,STEPS:userdata-int,RATIO:userdata-decimal,class:userdata
table\tSeat\tinterface demo.Seat\tclass:userdata
table\tWords\tdemo.Words\tclass:userdata
table\tTileOverlays\tdemo.TileOverlays\tclass:userdata
table\tSGlobalObjects\tdemo.Systems\tclass:userdata,getSystemCount:function,registerSystem:function
function\tisServer\tjava
function\tisClient\tjava
function\tgetTileOverlays\tjava
function\tcopyTable\tjava-overloaded
function\ttriggerEvent\tjava-overloaded
event\tOnFirst
event\tOnSecond
constant\tColor\tRED\tdemo.Color\tred
constant\tColor\tSTEPS\tdemo.Color\t3
constant\tColor\tRATIO\tdemo.Color\t0.5
shape\tdemo\tColor:classtable,Seat:classtable,inner:table
shape\tHolder\tfirst:table
shape\tHolder.first\tAdd:function,Remove:function
fired\t1\tOnFirst\t
fired\t2\tOnSecond\ttable
fired\t3\tlowercaseCustom\t
";

fn setup() -> (Lua, HostApi, SurfaceList) {
	let lua = Lua::new(LuaOptions::default()).unwrap();
	let surface = SurfaceList::parse(LIST).unwrap();
	let host = HostApi::new(HostRole::DedicatedServer);
	install_surface_with(&lua, &surface, &host.classes()).unwrap();
	host.install_globals(&lua).unwrap();
	(lua, host, surface)
}

fn run(
	lua: &Lua,
	chunk: &str,
) -> Vec<Value> {
	lua.eval(chunk, "=t").unwrap_or_else(|e| panic!("{chunk}: {e}"))
}

fn text(
	lua: &Lua,
	chunk: &str,
) -> String {
	run(lua, chunk)[0].as_text().unwrap()
}

#[test]
fn java_value_constants_print_the_text_the_list_gives_and_have_their_class() {
	let (lua, _, _) = setup();
	// V12: a number of another type is a userdata that prints as the number; V13: an enum value is an object.
	let kinds = text(&lua, "return type(Color.RED) .. type(Color.STEPS) .. type(Color.RATIO)");
	assert_eq!(kinds, "userdatauserdatauserdata");
	let shown = text(
		&lua,
		"return tostring(Color.RED) .. ' ' .. tostring(Color.STEPS) .. ' ' .. tostring(Color.RATIO)",
	);
	assert_eq!(shown, "red 3 0.5");
	let identity = run(
		&lua,
		"return Color.RED == Color.RED, Color.RED == Color.STEPS, Color.RED:getClass() == Color.class",
	);
	let answers: Vec<_> = identity.iter().map(|v| v.as_bool().unwrap()).collect();
	assert_eq!(answers, [true, false, true]);
}

#[test]
fn interfaces_have_no_get_class_and_special_entries_have_the_keys_the_list_gives() {
	let (lua, _, _) = setup();
	// Surface S3: the interface's method table lacks `getClass`; the plain metatable has only `__index`.
	let interface_methods = text(
		&lua,
		"local t = {} for k in pairs(__classmetatables[Seat.class].__index) do t[#t + 1] = k end table.sort(t) return table.concat(t, ',')",
	);
	assert_eq!(interface_methods, "sit");
	let keys = |class: &str| {
		text(
			&lua,
			&format!(
				"local t = {{}} for k in pairs(__classmetatables[{class}.class]) do t[#t + 1] = k end table.sort(t) return table.concat(t, ',')"
			),
		)
	};
	assert_eq!(keys("Color"), "__index");
	// Bridge M8: the words entry carries its functions in the metatable and indexes itself.
	assert_eq!(keys("Words"), "__index,len,upper");
	assert_eq!(
		text(&lua, "local mt = __classmetatables[Words.class] return tostring(mt.__index == mt)"),
		"true"
	);
	// The rows entry has a function `__index` and the restricted keys; the global `array` is that table.
	let rows = text(
		&lua,
		"local mt = array local t = {} for k in pairs(mt) do t[#t + 1] = k end table.sort(t) return type(mt.__index) .. ':' .. table.concat(t, ',') .. ':' .. mt.__metatable",
	);
	assert_eq!(rows, "function:__index,__len,__metatable,__newindex,new,push:restricted");
}

#[test]
fn package_tables_hold_class_tables_and_function_holders() {
	let (lua, _, _) = setup();
	let out = run(
		&lua,
		"return demo.Color == Color, demo.Seat == Seat, type(demo.inner), type(Holder.first.Add), type(Holder.first.Remove)",
	);
	assert_eq!(out[0].as_bool(), Some(true));
	assert_eq!(out[1].as_bool(), Some(true));
	assert_eq!(out[2].as_text().as_deref(), Some("table"));
	assert_eq!(out[3].as_text().as_deref(), Some("function"));
	assert_eq!(out[4].as_text().as_deref(), Some("function"));
}

#[test]
fn the_process_role_and_the_holders() {
	let (lua, _, _) = setup();
	let role = run(&lua, "return isServer(), isClient()");
	assert_eq!(role[0].as_bool(), Some(true));
	assert_eq!(role[1].as_bool(), Some(false));
	// One holder object for the whole run (probes 4 to 13 of the lua_values run).
	let same = run(
		&lua,
		"local a, b = getTileOverlays(), getTileOverlays() return type(a), rawequal(a, b)",
	);
	assert_eq!(same[0].as_text().as_deref(), Some("userdata"));
	assert_eq!(same[1].as_bool(), Some(true));
	// The systems registered so far are counted; the same name gives the same system.
	let count = run(
		&lua,
		"local a = SGlobalObjects.registerSystem('farm') local b = SGlobalObjects.registerSystem('farm') SGlobalObjects.registerSystem('trap') return SGlobalObjects.getSystemCount(), rawequal(a, b)",
	);
	assert_eq!(count[0].as_number(), Some(2.0));
	assert_eq!(count[1].as_bool(), Some(true));
}

#[test]
fn a_global_object_system_keeps_its_objects_and_answers_the_lookups_of_the_shipped_lua() {
	let (lua, _, _) = setup();
	let answers = text(
		&lua,
		"local sys = SGlobalObjects.registerSystem('farm')
		 local none = sys:getObjectCount() .. tostring(sys:getObjectAt(1, 1, 0)) .. tostring(sys:getObjectByIndex(0))
		 local a = sys:newObject(3, 4, 0)
		 local b = sys:newObject(20, 4, 0)
		 local found = rawequal(sys:getObjectAt(3, 4, 0), a) and rawequal(sys:getObjectByIndex(1), b) and rawequal(a:getSystem(), sys)
		 local chunk = sys:getObjectsInChunk(0, 0)
		 local near = sys:getObjectsAdjacentTo(4, 4, 0)
		 local far = sys:getObjectsInChunk(2, 0)
		 local data = rawequal(a:getModData(), a:getModData()) and not rawequal(a:getModData(), b:getModData())
		 sys:removeObject(a)
		 return table.concat({none, tostring(found), chunk:size(), near:size(), far:size(), tostring(data), sys:getObjectCount(), sys:getName(),
			 tostring(rawequal(SGlobalObjects.getSystemByName('farm'), sys)), tostring(SGlobalObjects.getSystemByName('trap')), tostring(SGlobalObjects.getSystemByIndex(1))}, ' ')",
	);
	assert_eq!(answers, "0nilnil true 1 1 1 true 1 farm true nil nil");
	// A new world loaded no saved systems, so it reports the version it was made with; the client's systems have no such call.
	assert_eq!(
		text(&lua, "return tostring(SGlobalObjects.registerSystem('farm'):loadedWorldVersion())"),
		"251"
	);
}

#[test]
fn copy_table_copies_deeply_and_replaces_the_destination() {
	let (lua, _, _) = setup();
	// Probes 15 to 18 and 20 of the lua_values run.
	let out = run(
		&lua,
		"local a = {1, 2, {x = 3}, y = 4} local b = copyTable(a) b[3].x = 9 b.y = 5 \
		 local d = {z = 1} local s = {y = 2, w = {v = 1}} local r = copyTable(d, s) \
		 local m = copyTable(setmetatable({x = 1}, {__index = {q = 2}})) \
		 return rawequal(a, b), a[3].x, a.y, rawequal(r, d), d.y, d.z, rawequal(d.w, s.w), m.x, m.q, getmetatable(m)",
	);
	assert_eq!(out[0].as_bool(), Some(false));
	assert_eq!(out[1].as_number(), Some(3.0));
	assert_eq!(out[2].as_number(), Some(4.0));
	assert_eq!(out[3].as_bool(), Some(true));
	assert_eq!(out[4].as_number(), Some(2.0));
	assert!(out[5].is_nil());
	assert_eq!(out[6].as_bool(), Some(false));
	assert_eq!(out[7].as_number(), Some(1.0));
	assert!(out[8].is_nil());
	assert!(out[9].is_nil());
}

#[test]
fn handlers_run_in_the_order_added_and_a_failing_one_does_not_stop_the_rest() {
	let (lua, host, _) = setup();
	lua.exec(
		"order = {} Events.OnFirst.Add(function(x) order[#order + 1] = 'a' .. tostring(x) end) \
		 Events.OnFirst.Add(function() error('boom') end) \
		 local gone = function() order[#order + 1] = 'gone' end Events.OnFirst.Add(gone) Events.OnFirst.Remove(gone) \
		 Events.OnFirst.Add(function() order[#order + 1] = 'b' end)",
		"=t",
	)
	.unwrap();
	let registry = host.event_registry().unwrap();
	let errors = registry.trigger("OnFirst", &[Value::Number(7.0)]).unwrap();
	assert_eq!(errors.len(), 1);
	assert!(errors[0].message.contains("boom"));
	assert_eq!(text(&lua, "return table.concat(order, ',')"), "a7,b");
	// triggerEvent and LuaEventManager.AddEvent: a new event can be added and fired by name from Lua.
	lua.exec(
		"hits = 0 Events.OnSecond.Add(function(a, b) hits = hits + a + b end) triggerEvent('OnSecond', 1, 2)",
		"=t",
	)
	.unwrap();
	assert_eq!(run(&lua, "return hits")[0].as_number(), Some(3.0));
}

#[test]
fn the_spawn_region_file_text_defines_a_function_with_one_region_per_map() {
	let (lua, _, _) = setup();
	let maps = vec!["First, KY".to_string(), "Second, KY".to_string()];
	lua.exec(&pz_lua_api::spawn_regions_text(&maps), "=regions").unwrap();
	let out = run(
		&lua,
		"local regions = SpawnRegions() return #regions, regions[2].name, regions[2].file",
	);
	assert_eq!(out[0].as_number(), Some(2.0));
	assert_eq!(out[1].as_text().as_deref(), Some("Second, KY"));
	assert_eq!(out[2].as_text().as_deref(), Some("media/maps/Second, KY/spawnpoints.lua"));
}

#[test]
fn the_start_events_are_in_the_list_in_order() {
	let (_, _, surface) = setup();
	let names: Vec<&str> = surface.start_events.iter().map(|e| e.name.as_str()).collect();
	assert_eq!(names, ["OnFirst", "OnSecond", "lowercaseCustom"]);
	assert_eq!(surface.start_events[1].arg_types, ["table"]);
}
