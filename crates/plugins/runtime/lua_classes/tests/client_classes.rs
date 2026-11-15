//! The client's classes through Lua, over an empty world: the interface elements and their tree, the fade clock, the
//! textures of an invented install, the files of the user's Lua folder, the core object and the colours (spec/ui/element-tree.md, fonts-and-text.md,
//! textures.md, windows-and-widgets.md W14, options.md O15). Needs no game files: the install is made here.

mod support;

use std::cell::RefCell;
use std::fs;
use std::rc::Rc;

use pz_assets::InterfaceTextures;
use pz_lua::Value;
use pz_ui::ElementId;
use support::{fixture, scratch};

#[test]
fn a_fresh_element_has_the_defaults_and_stores_floats() {
	let f = fixture();
	assert_eq!(f.number("local e = UIElement.new({}) return e:getWidth() + e:getHeight()"), 512.0);
	assert_eq!(
		f.number("local e = UIElement.new({}) e:setX(0.1) return e:getX()"),
		f64::from(0.1f32)
	);
	assert_eq!(f.text("local e = UIElement.new({}) return tostring(e:isVisible()) .. tostring(e:isAnchorTop()) .. tostring(e:isAnchorRight())"), "truetruefalse");
}

#[test]
fn children_give_absolute_positions_and_the_parent_is_kept() {
	let f = fixture();
	let sum = f.number(
		"local a, b = UIElement.new({}), UIElement.new({}) a:setX(10.9) b:setX(5.2) a:AddChild(b) \
		 return a:getAbsoluteX() * 1000 + b:getAbsoluteX()",
	);
	assert_eq!(sum, 10_000.0 + 15.0);
	assert!(matches!(
		f.run(
			"local a, b = UIElement.new({}), UIElement.new({}) a:AddChild(b) return b:getParent() == a"
		)[0],
		Value::Bool(true)
	));
}

#[test]
fn a_subclass_of_the_element_is_accepted_as_a_child() {
	let f = fixture();
	// A text box is an element: it can be added to an element.
	assert_eq!(f.number("local a = UIElement.new({}) local b = UITextBox2.new(nil, 3, 4, 50, 20, 'x', false) a:AddChild(b) return b:getAbsoluteX() + b:getHeight()"), 23.0);
}

#[test]
fn the_root_list_changes_at_the_next_update_not_at_the_call() {
	let f = fixture();
	f.run("UIManager.AddUI(UIElement.new({})) UIManager.AddUI(UIElement.new({}))");
	assert!(f.client().tree.borrow().roots().is_empty());
	f.client().tree.borrow_mut().apply_root_changes();
	assert_eq!(f.client().tree.borrow().roots(), [ElementId(0), ElementId(1)]);
}

#[test]
fn the_windows_of_player_zero_are_recorded_and_another_players_are_not() {
	let f = fixture();
	f.run("local a, b = UIElement.new({}), UIElement.new({}) UIManager.setPlayerInventory(0, a, b) UIManager.setPlayerInventoryTooltip(0, b, a)");
	let panels = &f.client().inventory_panels;
	assert_eq!(panels.windows.get(), Some((ElementId(0), ElementId(1))));
	assert_eq!(panels.tooltips.get(), Some((ElementId(1), ElementId(0))));
	f.run(
		"local a, b = UIElement.new({}), UIElement.new({}) UIManager.setPlayerInventory(1, a, b)",
	);
	assert_eq!(panels.windows.get(), Some((ElementId(0), ElementId(1))));
}

#[test]
fn the_health_panel_is_an_element_that_starts_hidden_at_the_place_it_was_made() {
	let f = fixture();
	assert_eq!(
		f.text("local p = NewHealthPanel.new(7, 9, nil) p:SetCharacter(nil) return p:getX() .. ' ' .. p:getY() .. ' ' .. tostring(p:isVisible())"),
		"7 9 false"
	);
}

#[test]
fn the_name_of_an_element_comes_from_its_table() {
	let f = fixture();
	assert_eq!(
		f.text("local t = {Type = 'MainScreen'} return UIElement.new(t):getUIName()"),
		"MainScreen"
	);
	assert_eq!(
		f.text("local t = {Type = 'ISPanel', name = 'left'} return UIElement.new(t):getUIName()"),
		"ISPanel: left"
	);
}

#[test]
fn a_fade_clock_rises_when_updated_and_turns_around_on_set_fade_in() {
	let f = fixture();
	f.client().ui_clock.set((0.0, 40.0));
	let fraction = f.number(
		"local t = UITransition.new() t:setIgnoreUpdateTime(true) t:update() t:update() t:update() return t:fraction()",
	);
	assert!((fraction - 0.8).abs() < 1e-6, "{fraction}");
	let back = f.number(
		"local t = UITransition.new() t:setIgnoreUpdateTime(true) t:update() t:update() t:setFadeIn(false) return t:getElapsed()",
	);
	assert!((back - 120.0).abs() < 1e-3, "{back}");
}

#[test]
fn a_texture_has_the_size_of_its_picture_file_and_a_missing_one_is_nil() {
	let f = fixture();
	let install = scratch("textures");
	fs::create_dir_all(install.join("media/ui")).unwrap();
	let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
	png.extend_from_slice(b"IHDR");
	png.extend_from_slice(&48i32.to_be_bytes());
	png.extend_from_slice(&20i32.to_be_bytes());
	fs::write(install.join("media/ui/Plain.png"), png).unwrap();
	f.client()
		.textures
		.borrow_mut()
		.use_install(std::sync::Arc::new(InterfaceTextures::read_install(&install)));
	assert_eq!(
		f.number(
			"local t = getTexture('media/ui/plain.png') return t:getWidth() * 100 + t:getHeight()"
		),
		4820.0
	);
	assert!(f.run("return getTexture('media/ui/missing.png')")[0].is_nil());
	assert!(matches!(
		f.run("return getTexture('media/ui/Plain.png') == getTexture('media/ui/plain.png')")[0],
		Value::Bool(true)
	));
	fs::remove_dir_all(&install).unwrap();
}

#[test]
fn the_files_of_the_users_lua_folder_round_trip_and_refuse_a_parent_path() {
	let f = fixture();
	let cache = scratch("files");
	f.client().cache_dir.replace(Some(cache.clone()));
	f.run(
		"local w = getFileWriter('keys.ini', true, false) w:write('VERSION=2\\r\\nA=1') w:close()",
	);
	assert_eq!(
		f.text(
			"local r = getFileReader('keys.ini', false) return r:readLine() .. '|' .. r:readLine()"
		),
		"VERSION=2|A=1"
	);
	assert!(
		f.run(
			"local r = getFileReader('keys.ini', false) r:readLine() r:readLine() return r:readLine()"
		)[0]
		.is_nil()
	);
	assert!(f.run("return getFileReader('../outside.ini', true)")[0].is_nil());
	assert!(f.run("return getFileWriter('keys.exe', true, false)")[0].is_nil());
	assert_eq!(f.text("return tostring(cacheFileExists('keys.ini'))"), "true");
	fs::remove_dir_all(&cache).unwrap();
}

#[test]
fn the_terms_screen_takes_two_words_and_refuses_the_rest() {
	let f = fixture();
	assert!(!f.client().terms_screen_created.get());
	let log = Rc::new(RefCell::new(Vec::<String>::new()));
	let sink = log.clone();
	f.lua.set_logger(move |entry| sink.borrow_mut().push(entry.message.clone()));
	let bits = pz_lua::HandleBits {
		raw: 0,
		kind: pz_lua::HOST_OBJECT_KIND,
	};
	let screen = f.lua.make_object(bits, "TermsOfServiceState").expect("the class is installed");
	f.lua.globals().set_str("screen", &screen).unwrap();
	f.run("screen:fromLua0('created') screen:fromLua0('exit') screen:fromLua0('other')");
	assert!(f.client().terms_screen_created.get() && f.client().terms_screen_exit_asked.get());
	assert!(log.borrow().iter().any(|m| m.contains("unhandled")), "{:?}", log.borrow());
}

#[test]
fn the_core_object_answers_the_window_and_the_version() {
	let f = fixture();
	let bits = pz_lua::HandleBits {
		raw: 0,
		kind: pz_lua::HOST_OBJECT_KIND,
	};
	let core = f.lua.make_object(bits, "Core").expect("the class is installed");
	f.lua.globals().set_str("core", &core).unwrap();
	assert_eq!(
		f.number("return core:getScreenWidth() * 10000 + core:getScreenHeight()"),
		12_800_720.0
	);
	assert_eq!(f.text("return core:getVersion()"), "42.22.0 e013dbb529");
	assert_eq!(f.text("return core:getOptionControllerButtonStyleString()"), "XBOX");
	assert_eq!(f.number("return core:getOptionFontSizeReal()"), 1.0);
}

#[test]
fn a_colour_object_keeps_its_four_numbers() {
	let f = fixture();
	let sum = f.number("local c = ColorInfo.new(0.25, 0.5, 0.75, 1) c:set(1, 0, 0.5, 1) return c:getR() * 100 + c:getG() * 10 + c:getB()");
	assert_eq!(sum, 100.5);
	assert_eq!(f.number("return ColorInfo.new():getA()"), 1.0);
}

// windows-and-widgets W16 and W17: a radial menu is twice its outer radius wide, keeps its slices and finds the slice under a point.
#[test]
fn a_radial_menu_has_the_size_of_its_outer_radius_and_finds_the_slice_under_a_point() {
	let f = fixture();
	assert_eq!(
		f.text(
			"local m = RadialMenu.new(10, 20, 20, 100) m:addSlice('a', nil) m:addSlice('b', nil) m:addSlice('c', nil) m:addSlice('d', nil) \
			 local out = {tostring(m:getWidth()), tostring(m:getHeight())} \
			 for _, p in ipairs({{100, 50}, {150, 100}, {100, 100}, {100, 150}, {105, 100}}) do out[#out + 1] = tostring(m:getSliceIndexFromMouse(p[1], p[2])) end \
			 return table.concat(out, ' ')"
		),
		"200 200 0 1 -1 2 -1"
	);
	assert_eq!(f.text("local m = RadialMenu.new(0, 0, 20, 100) m:addSlice('a', nil) m:clear() m:setJoypad(0) return tostring(m:getSliceIndexFromJoypad(0))"), "-1");
}

// widgets-java V7 and V8: a round bar limits its value to 0 to 1; a gauge is as large as nothing without a picture and keeps its place.
#[test]
fn the_round_bar_limits_its_value() {
	let f = fixture();
	assert_eq!(
		f.text("local b = RadialProgressBar.new({}, nil) b:setValue(2) local high = b:getValue() b:setValue(-3) return tostring(high) .. ' ' .. tostring(b:getValue())"),
		"1 0"
	);
	assert_eq!(f.number("local g = VehicleGauge.new(nil, 0, 0, 0, 180) g:setValue(-1) g:setNeedleWidth(30) g:setTexture(nil) return g:getX()"), 0.0);
}

// hair-voice H4 to H6 over an invented install: the lists keep the file's order, a name is found ignoring case, the empty name finds Bald, and a beard
// list starts with the extra style that has no name.
#[test]
fn the_hair_and_beard_style_lists_come_from_the_install_files() {
	let f = fixture();
	let install = scratch("hair");
	let folder = install.join("media/hairStyles");
	fs::create_dir_all(&folder).unwrap();
	fs::write(
		folder.join("hairStyles.xml"),
		"<hairStyles><male><name>Bald</name></male><male><name>Picard</name><level>2</level><model>m</model><texture>t</texture></male>\
		 <female><name>Long</name></female></hairStyles>",
	)
	.unwrap();
	fs::write(
		folder.join("beardStyles.xml"),
		"<beardStyles><style><name>Full</name><level>3</level></style></beardStyles>",
	)
	.unwrap();
	f.client().install.replace(Some(install));
	assert_eq!(
		f.text(
			"local h = getHairStylesInstance() local out = {} \
			 out[#out + 1] = h:FindMaleStyle('PICARD'):getName() .. h:FindMaleStyle('PICARD'):getLevel() \
			 out[#out + 1] = h:FindMaleStyle(''):getName() \
			 out[#out + 1] = tostring(h:FindMaleStyle('Long')) \
			 out[#out + 1] = h:FindFemaleStyle('long'):getName() \
			 out[#out + 1] = h:getAllMaleStyles():size() .. ',' .. h:getAllMaleStyles():get(1):getName() .. tostring(h:FindMaleStyle('picard'):isValid()) \
			 out[#out + 1] = getBeardStylesInstance():FindStyle('full'):getLevel() .. ',' .. getBeardStylesInstance():getAllStyles():size() \
			 return table.concat(out, ' ')"
		),
		"Picard2 Bald nil Long 2,Picardtrue 3,2"
	);
}

// clothing D2 and the interface names: a part's display name is its health-panel text key until a language gives the text, `MAX` stands after the 17 parts,
// and no cheat and no animal zone exists.
#[test]
fn the_body_part_names_the_cheat_list_and_the_animal_zones_answer() {
	let f = fixture();
	assert_eq!(
		f.text(
			"return BodyPartType.getDisplayName(BodyPartType.UpperLeg_L) .. ' ' .. BodyPartType.getDisplayName(BodyPartType.MAX) .. ' ' .. tostring(BodyPartType.ToIndex(BodyPartType.MAX))"
		),
		"IGUI_health_Left_Thigh IGUI_health_Unknown_Body_Part 17"
	);
	assert_eq!(
		f.text(
			"return tostring(getCheatTypes():size()) .. tostring(DesignationZoneAnimal.getAllZones():size())"
		),
		"00"
	);
	assert_eq!(f.text("return tostring(screenToIsoX(0, 10, 10, 0))"), "nil");
}
