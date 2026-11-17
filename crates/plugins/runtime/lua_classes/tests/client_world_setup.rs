//! The engine names of the world's set-up through Lua over an empty client (slice step S0.1; spec/sim/live-start.md LS1, LS5, LS31, LS36;
//! spec/ui/core-and-misc-api.md N9, N12, N14; spec/data/sandbox-options.md D5, V5): the spawn region and the map information the screens use, the cell limits of
//! the maps, the zones and tables the map's Lua registers, the sprite properties, the world generator's parameters, the sandbox helpers, the resource locations and
//! the collection classes. Invented maps in a scratch install; the sandbox option table is the repository's own spec data.

#[allow(dead_code, reason = "the shared fixture also holds the scratch folders other tests use")]
mod support;

use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::rc::Rc;

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_core::local_config::repo_root;
use pz_lua::{HOST_OBJECT_KIND, HandleBits, Lua, LuaOptions, Value};
use pz_lua_classes::sim_api::{CellLayout, OptionBook, SimApi, SimInputs, install_sim_api};
use pz_lua_classes::support::client::map_data_registry::RegistrationKind;
use pz_lua_classes::support::client::table_helpers::install_table_helpers;
use pz_lua_classes::support::client::zone_book::ZoneKind;
use support::scratch;

struct World {
	lua: Lua,
	api: SimApi,
	/// What the host's calls logged: a call that fails with a host exception is logged and answers nothing.
	log: Rc<RefCell<Vec<String>>>,
}

/// A client over an empty world with the repository's sandbox option table.
fn world() -> World {
	let spec = |name: &str| fs::read_to_string(repo_root().join("spec/data").join(name)).unwrap();
	let options =
		OptionBook::from_tables(&spec("sandbox-options.tsv"), &spec("server-options.tsv"))
			.expect("the option tables parse");
	let character_host = Rc::new(RefCell::new(CharacterHost::new(1, HostSetup::default())));
	let inputs = SimInputs {
		options,
		professions: Vec::new(),
		cell: CellLayout {
			room_from: (0, 0),
			room_to: (0, 0),
		},
	};
	let lua = Lua::new(LuaOptions::default()).expect("the VM starts");
	let log = Rc::new(RefCell::new(Vec::new()));
	let sink = log.clone();
	lua.set_logger(move |entry| sink.borrow_mut().push(entry.message.clone()));
	let api = install_sim_api(&lua, character_host, inputs).expect("the API installs");
	install_table_helpers(&lua).expect("the table helpers install");
	World {
		lua,
		api,
		log,
	}
}

impl World {
	fn run(
		&self,
		source: &str,
	) -> Vec<Value> {
		self.lua.eval(source, "=world-setup").unwrap_or_else(|why| panic!("{why}"))
	}

	fn text(
		&self,
		source: &str,
	) -> String {
		self.run(source).first().and_then(Value::as_text).expect("a text")
	}

	fn number(
		&self,
		source: &str,
	) -> f64 {
		self.run(source).first().and_then(Value::as_number).expect("a number")
	}

	fn is_true(
		&self,
		source: &str,
	) -> bool {
		self.run(source).first().and_then(Value::as_bool).expect("a boolean")
	}

	/// The one object of a class that the API list makes a constant of (`WorldGenParams.INSTANCE`), which an empty list does not.
	fn give_instance(
		&self,
		class: &str,
		field: &str,
	) {
		let bits = HandleBits {
			raw: 0,
			kind: HOST_OBJECT_KIND,
		};
		let object = self.lua.make_object(bits, class).expect("the class is registered");
		let Ok(Value::Table(table)) = self.lua.globals().get_str(class) else {
			panic!("no class table {class}");
		};
		table.set_str(field, &object).unwrap();
	}

	fn logged(
		&self,
		part: &str,
	) -> bool {
		self.log.borrow().iter().any(|line| line.contains(part))
	}

	fn install_at(
		&self,
		install: &Path,
	) {
		self.api.host().client().install.replace(Some(install.to_path_buf()));
	}
}

/// An install with one map folder: its `map.info` text and the names of its files.
fn install_with_map(
	folder: &str,
	map_info: &str,
	files: &[&str],
) -> std::path::PathBuf {
	let install = scratch("world-setup");
	let map = install.join("media/maps").join(folder);
	fs::create_dir_all(&map).unwrap();
	fs::write(map.join("map.info"), map_info).unwrap();
	for file in files {
		fs::write(map.join(file), "").unwrap();
	}
	install
}

#[test]
fn the_spawn_region_the_screen_chose_is_kept_for_the_engine() {
	let w = world();
	assert!(w.run("return getWorld():getSpawnRegion()")[0].is_nil());
	w.run("setSpawnRegion('Rosewood, KY')");
	assert_eq!(w.text("return getWorld():getSpawnRegion()"), "Rosewood, KY");
}

#[test]
fn the_map_information_is_the_map_info_file_under_the_translation_of_the_language() {
	let w = world();
	let install = install_with_map(
		"Town",
		"title=Town P.O.T\nlots=Base\nlots=Other\ndescription=a\ndescription=b\nzoomX=11181\nzoomS=13.5\ndemoVideo=Town.bik\nonly_for_game_mode=GameMode.Tutorial\n",
		&["spawnSelectImagePyramid.zip"],
	);
	let translate = install.join("media/lua/shared/Translate/EN");
	fs::create_dir_all(&translate).unwrap();
	fs::write(translate.join("Town.json"), r#"{"title": "Town, KY"}"#).unwrap();
	w.install_at(&install);
	let _ = &install;
	assert_eq!(w.text("return getMapInfo('Town').title"), "Town, KY");
	assert_eq!(w.text("return getMapInfo('Town').description"), "ab");
	assert_eq!(w.text("return getMapInfo('Town;Other').demoVideo"), "Town.bik");
	assert_eq!(w.number("return getMapInfo('Town').zoomX"), 11181.0);
	assert_eq!(w.number("return getMapInfo('Town').zoomS"), 13.5);
	assert_eq!(w.text("return tostring(getMapInfo('Town').only_for_game_mode)"), "Tutorial");
	// the screens compare it with the world's game mode object: the map is listed for that mode only
	let same = w.run("getWorld():setGameMode('Tutorial') return getMapInfo('Town').only_for_game_mode == getWorld():getGameMode()");
	assert_eq!(same[0].as_bool(), Some(true));
	let town = install.join("media/maps/Town").to_string_lossy().into_owned();
	assert_eq!(w.text("return getMapInfo('Town').dir"), town);
	assert!(w.run("return getMapInfo('Town').zoomY")[0].is_nil());
	assert!(w.run("return getMapInfo('Town').thumb")[0].is_nil());
	assert_eq!(
		w.text("return getMapInfo('Town').spawnSelectImagePyramid"),
		format!("{town}/spawnSelectImagePyramid.zip")
	);
	// the lots table holds one entry whatever the file says: the last (Q210)
	assert_eq!(w.text("local lots = getMapInfo('Town').lots return #lots .. lots[1]"), "1Other");
	assert!(w.run("return getMapInfo('Nowhere')")[0].is_nil());
}

#[test]
fn the_cell_limits_are_the_cells_of_the_active_maps_and_the_generator_extent_without_any() {
	let w = world();
	assert_eq!(w.number("return getCellMinX()"), -250.0);
	assert_eq!(w.number("return getWorld():getMetaGrid():getMaxY()"), 250.0);
	let install = install_with_map(
		"A",
		"title=A\n",
		&["1_2.lotheader", "-3_5.lotheader", "4_-1.lotheader", "world_9_9.lotpack"],
	);
	w.install_at(&install);
	w.run("getWorld():setMap('A')");
	assert_eq!(w.number("return getCellMinX()"), -3.0);
	assert_eq!(w.number("return getCellMaxX()"), 4.0);
	assert_eq!(w.number("return getCellMinY()"), -1.0);
	assert_eq!(w.number("return getCellMaxY()"), 5.0);
	let grid = "local grid = getWorld():getMetaGrid() ";
	assert_eq!(w.number(&format!("{grid} return grid:getMinX() * 1000 + grid:getMaxX()")), -2996.0);
	assert_eq!(w.number(&format!("{grid} return grid:getWidth() * 100 + grid:getHeight()")), 807.0);
}

#[test]
fn registered_zones_are_stored_by_kind_with_their_rectangle() {
	let w = world();
	w.run("getWorld():registerVehiclesZone('lot', 'Parking', 10, 20, 0, 30, 40, {Rate = 5})");
	w.run("getWorld():registerZone('town', 'TownZone', 1, 2, 0, 3, 4)");
	w.run("getWorld():registerRoomTone('r', 'Hall', 5, 6, 1, 7, 8, {})");
	w.run("getWorld():registerMannequinZone('m', 'Mannequin', 0, 0, 0, 1, 1, {})");
	w.run("getWorld():getMetaGrid():registerWorldGenZone('w', 'WorldGen', 9, 9, 0, 2, 2, {})");
	w.run("getWorld():registerWaterZone(1, 2, 3, 4, 5, 6)");
	w.run("getWorld():registerWaterFlow(1.5, 2.5, 90, 0.5)");
	let client = w.api.host().client();
	let zones = client.zones.borrow();
	for (kind, count) in [
		(ZoneKind::Vehicles, 1),
		(ZoneKind::Plain, 1),
		(ZoneKind::RoomTone, 1),
		(ZoneKind::Mannequin, 1),
		(ZoneKind::WorldGen, 1),
	] {
		assert_eq!(zones.count(kind), count, "{kind:?}");
	}
	let parking = &zones.zones()[0];
	assert_eq!((parking.name.as_str(), parking.type_name.as_str()), ("lot", "Parking"));
	assert_eq!(
		(parking.x, parking.y, parking.z, parking.width, parking.height),
		(10, 20, 0, 30, 40)
	);
	assert!(parking.properties.is_some());
	assert_eq!(zones.water_zones().len(), 1);
	assert_eq!(zones.water_flows()[0].0, [1.5, 2.5, 90.0, 0.5]);
}

#[test]
fn a_geometry_zone_is_the_box_around_its_points() {
	let w = world();
	w.run("getWorld():getMetaGrid():registerGeometryZone('g', 'Forest', 0, 'polygon', {10, 20, 30, 40, 50, 5}, {})");
	let client = w.api.host().client();
	let zones = client.zones.borrow();
	let zone = &zones.zones()[0];
	assert_eq!(zone.kind, ZoneKind::Geometry);
	assert_eq!((zone.x, zone.y, zone.width, zone.height), (10, 5, 40, 35));
	assert_eq!(zone.geometry.as_deref(), Some("polygon"));
	assert_eq!(zone.points, [10, 20, 30, 40, 50, 5]);
}

#[test]
fn removing_a_lot_directory_and_the_zone_checks_leave_the_lua_registered_zones() {
	let w = world();
	w.run("getWorld():registerZone('a', 'Region', 0, 0, 0, 1, 1)");
	w.run("getWorld():removeZonesForLotDirectory('Muldraugh, KY')");
	w.run("getWorld():checkVehiclesZones() getWorld():registerNavZones()");
	assert_eq!(w.api.host().client().zones.borrow().count(ZoneKind::Plain), 1);
}

#[test]
fn the_tables_the_maps_lua_registers_are_kept_under_their_kind() {
	let w = world();
	w.run("BentFences.getInstance():addFenceTiles(3, {a = 1})");
	w.run("BrokenFences.getInstance():addBrokenTiles({a = 1}) BrokenFences.getInstance():addDebrisTiles({b = 2})");
	w.run("local load = function() end MapObjects.OnLoadWithSprite('camping_01_4', load, 5) MapObjects.OnLoadWithSprite({'a', 'b'}, load, 7) MapObjects.OnNewWithSprite('c', load, 1)");
	w.run("local api = Basements.getAPIv1() api:addAccessDefinitions('f', {}) api:addBasementDefinitions('f', {}) api:addSpawnLocations('f', {}) api:registerBasementSpawnLocation('f', 'n', 't', 1, 2, 3, 4, 5, {})");
	w.run("TemplateText.RegisterKey('Key', {'x', 'y'})");
	let client = w.api.host().client();
	let registry = client.map_data.borrow();
	let key_of = |kind| registry.of(kind).map(|entry| entry.key.clone()).collect::<Vec<_>>();
	assert_eq!(key_of(RegistrationKind::BentFences), ["3"]);
	assert_eq!(registry.count(RegistrationKind::BrokenFenceTiles), 1);
	assert_eq!(registry.count(RegistrationKind::DebrisTiles), 1);
	assert_eq!(key_of(RegistrationKind::SpriteLoadHandler), ["camping_01_4", "a", "b"]);
	assert_eq!(key_of(RegistrationKind::SpriteNewHandler), ["c"]);
	let priorities: Vec<i64> =
		registry.of(RegistrationKind::SpriteLoadHandler).map(|entry| entry.priority).collect();
	assert_eq!(priorities, [5, 7, 7]);
	for kind in [
		RegistrationKind::BasementAccess,
		RegistrationKind::BasementDefinitions,
		RegistrationKind::BasementSpawnLocations,
		RegistrationKind::BasementSpawnLocation,
		RegistrationKind::TemplateKey,
	] {
		assert_eq!(registry.count(kind), 1, "{kind:?}");
	}
}

#[test]
fn a_sprite_keeps_the_properties_the_lua_sets_by_name_flag_and_pair() {
	let w = world();
	w.give_instance("IsoSpriteManager", "instance");
	let get = "local sprite = IsoSpriteManager.instance:getSprite('floors_01_0') local props = sprite:getProperties() ";
	assert_eq!(w.text(&format!("{get} return sprite:getName()")), "floors_01_0");
	assert!(!w.is_true(&format!("{get} return props:has('IsMoveAble')")));
	w.run(&format!("{get} props:set('IsMoveAble', '1') props:set('Solid')"));
	assert!(w.is_true(&format!("{get} return props:has('IsMoveAble') and props:has('Solid')")));
	w.run(&format!("{get} props:unset('IsMoveAble')"));
	assert!(!w.is_true(&format!("{get} return props:has('IsMoveAble')")));
	assert!(w.is_true(&format!("{get} return props:has('Solid')")), "another name's flag stays");
	// a sprite asked for again is the same one, and one never made has no number
	assert!(w.is_true(
		"return IsoSpriteManager.instance:getSprite('floors_01_0'):getProperties():has('Solid')"
	));
	assert!(w.run("return IsoSpriteManager.instance:getSprite(99)")[0].is_nil());
	assert_eq!(w.text("return IsoSpriteManager.instance:getSprite(0):getName()"), "floors_01_0");
}

#[test]
fn the_world_generators_parameters_and_file_list_are_kept() {
	let w = world();
	w.give_instance("WorldGenParams", "INSTANCE");
	w.give_instance("WorldGenUtils", "INSTANCE");
	w.run("WorldGenParams.INSTANCE:setSeedString('abc') WorldGenParams.INSTANCE:setMinXCell(-4) WorldGenParams.INSTANCE:setMaxYCell(9)");
	assert_eq!(w.text("return WorldGenParams.INSTANCE:getSeedString()"), "abc");
	assert_eq!(
		w.number(
			"return WorldGenParams.INSTANCE:getMinXCell() * 100 + WorldGenParams.INSTANCE:getMaxYCell()"
		),
		-391.0
	);
	let seed = w.text("return WorldGenUtils.INSTANCE:generateSeed()");
	assert_eq!(seed.len(), 12);
	assert!(seed.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()));
	let install = scratch("world-gen");
	let folder = install.join("media/lua/server/WorldGen/biomes/map");
	fs::create_dir_all(&folder).unwrap();
	fs::write(folder.join("b.lua"), "").unwrap();
	fs::write(folder.join("a.lua"), "").unwrap();
	w.install_at(&install);
	w.run("WorldGenUtils.INSTANCE:getFiles('lua/server/WorldGen/biomes/map')");
	assert_eq!(w.number("return WorldGenUtils.INSTANCE:getFilesNum()"), 2.0);
	assert_eq!(
		w.text("return WorldGenUtils.INSTANCE:getFile(0)"),
		"media/lua/server/WorldGen/biomes/map/a.lua"
	);
	w.run("return WorldGenUtils.INSTANCE:getFile(2)");
	assert!(w.logged("index out of range"));
}

#[test]
fn a_resource_location_splits_at_the_first_colon_and_defaults_the_namespace() {
	let w = world();
	assert_eq!(w.text("return tostring(ResourceLocation.of('Hammer'))"), "base:Hammer");
	assert_eq!(w.text("return ResourceLocation.of('Hammer'):getNamespace()"), "base");
	assert_eq!(w.text("return ResourceLocation.of('mod:Tools/Hammer'):getNamespace()"), "mod");
	assert_eq!(w.text("return ResourceLocation.of('mod:Tools/Hammer'):getPath()"), "Tools/Hammer");
}

#[test]
fn the_sandbox_helpers_copy_values_and_draw_the_shutoff_days() {
	let w = world();
	w.run("getSandboxOptions():set('DayLength', 3)");
	w.run("local copy = SandboxOptions.new() copy:set('DayLength', 5) copy:copyValuesFrom(getSandboxOptions()) value = copy:getOptionByName('DayLength'):getValue()");
	assert_eq!(w.number("return value"), 3.0);
	w.run("local copy = SandboxOptions.new() copy:set('DayLength', 6) getSandboxOptions():copyValuesFrom(copy)");
	assert_eq!(w.number("return getSandboxOptions():getOptionByName('DayLength'):getValue()"), 6.0);
	w.run("SandboxOptions.new():copyValuesFrom(nil)");
	assert!(w.logged("not a sandbox options object"));
	for _ in 0..50 {
		let water = w.number("return getSandboxOptions():randomWaterShut(2)");
		let power = w.number("return getSandboxOptions():randomElectricityShut(2)");
		assert!((0.0..30.0).contains(&water) && (14.0..30.0).contains(&power), "{water} {power}");
	}
	assert_eq!(w.number("return getSandboxOptions():randomWaterShut(9)"), 2147483647.0);
	assert_eq!(w.number("return getSandboxOptions():randomElectricityShut(1)"), -1.0);
}

#[test]
fn a_text_options_comma_list_is_a_set_without_white_space() {
	let w = world();
	let option = "local option = getSandboxOptions():getOptionByName('WorldItemRemovalList') ";
	assert!(w.is_true(&format!("{option} return option:getSplitCSVList():contains('Base.Hat')")));
	w.run(&format!("{option} option:setValue('Base.A, Base.B ,Base.C')"));
	assert_eq!(w.number(&format!("{option} return option:getSplitCSVList():size()")), 3.0);
	assert!(w.is_true(&format!("{option} return option:getSplitCSVList():contains('Base.B')")));
	assert!(!w.is_true(&format!("{option} return option:getSplitCSVList():contains('Base.D')")));
	w.run(&format!("{option} option:setValue('')"));
	assert_eq!(w.number(&format!("{option} return option:getSplitCSVList():size()")), 1.0);
	assert!(w.is_true(&format!("{option} return option:getSplitCSVList():contains('')")));
}

#[test]
fn the_collection_classes_keep_values_once_and_in_order() {
	let w = world();
	assert_eq!(
		w.number(
			"local set = HashSet.new() set:add('a') set:add('b') set:add('a') return set:size()"
		),
		2.0
	);
	assert!(w.is_true("local set = HashSet.new() set:add(3) return set:contains(3) and not set:contains(4) and not set:isEmpty()"));
	assert!(w.is_true("local set = HashSet.new() set:add('a') return set:remove('a') and set:isEmpty() and not set:remove('a')"));
	assert_eq!(w.text("local stack = Stack.new() stack:push('a') stack:push('b') return stack:pop() .. stack:peek() .. stack:size()"), "ba1");
	assert!(
		w.is_true("local stack = Stack.new() return stack:isEmpty() and not stack:contains('x')")
	);
	w.run("Stack.new():pop()");
	assert!(w.logged("EmptyStackException"));
	assert!(w.run("local map = HashMap.new() return map:put('k', 1)")[0].is_nil());
	assert_eq!(w.number("local map = HashMap.new() map:put('k', 1) local before = map:put('k', 2) return before * 10 + map:get('k')"), 12.0);
	assert!(w.is_true(
		"local map = HashMap.new() map:put('k', 1) return map:containsKey('k') and map:size() == 1"
	));
}

#[test]
fn merging_tables_keeps_the_lists_in_order_and_skips_other_keys() {
	let w = world();
	assert_eq!(w.text("local merged = mergeTable({1, 2}, {3}, {a = 1}) return #merged .. ':' .. merged[1] .. merged[2] .. merged[3]"), "3:123");
	assert_eq!(w.number("return #mergeTable()"), 0.0);
	assert!(w.lua.eval("mergeTable({1}, nil)", "=not-a-table").is_err());
}

#[test]
fn the_inert_answers_of_the_first_slice_are_the_specs() {
	let w = world();
	assert!(!w.is_true("return RainManager.isRaining()"));
	assert!(!w.is_true("return ErosionMain.getInstance():getConfig():getDebug():getEnabled()"));
	let same = "return GameTime.getInstance():getModData() == GameTime.getInstance():getModData()";
	assert!(w.is_true(same));
	assert!(w.is_true("local data = GameTime.getInstance():getModData() data.x = 1 return GameTime.getInstance():getModData().x == 1"));
}
