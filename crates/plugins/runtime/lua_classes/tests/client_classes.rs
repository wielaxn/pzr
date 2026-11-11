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
