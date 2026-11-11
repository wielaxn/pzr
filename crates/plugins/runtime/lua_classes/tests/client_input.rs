//! The input classes over an empty client: the key table, the binding table, the key queries, the mouse getters, the controller bindings and the
//! performance settings (spec/ui/input.md I2, I18, I22, I28, I29, I31, I32; spec/ui/joypad.md J20; spec/ui/scaling.md S15). The frame's routing
//! and the shipped Lua are in `pz-lua-api`'s `client_input` tests.

#[allow(dead_code, reason = "the shared fixture also holds the scratch folders other tests use")]
mod support;

use support::fixture;

/// Runs `source` in a fresh client and gives the text of its first result.
fn eval(source: &str) -> String {
	let f = fixture();
	f.run(source)
		.first()
		.map(|v| v.as_text().unwrap_or_else(|| format!("{v:?}")))
		.unwrap_or_default()
}

#[test]
fn the_keyboard_constants_are_the_stock_codes() {
	assert_eq!(
		eval(
			"return Keyboard.KEY_ESCAPE .. ',' .. Keyboard.KEY_J .. ',' .. Keyboard.KEY_LWIN .. ',' .. Keyboard.KEY_RMETA .. ',' .. Keyboard.KEY_NONE"
		),
		"1,36,219,220,0"
	);
	assert_eq!(eval("return Keyboard.KEYBOARD_SIZE .. ',' .. Keyboard.CHAR_NONE"), "256,0");
}

#[test]
fn the_mouse_buttons_as_keys_are_ten_thousand_and_up() {
	assert_eq!(
		eval("return Mouse.LMB .. ',' .. Mouse.RMB .. ',' .. Mouse.MMB .. ',' .. Mouse.BTN_OFFSET"),
		"10000,10001,10002,10000"
	);
}

#[test]
fn the_key_names_are_the_tables_and_the_codes_come_back() {
	assert_eq!(
		eval(
			"return Keyboard.getKeyName(1) .. ',' .. Keyboard.getKeyName(71) .. ',' .. Keyboard.getKeyName(219)"
		),
		"ESCAPE,KP_7,LMETA"
	);
	assert_eq!(eval("return tostring(Keyboard.getKeyName(255))"), "nil");
	assert_eq!(
		eval(
			"return getKeyCode('Left SHIFT') .. ',' .. getKeyCode('W') .. ',' .. getKeyCode('nothing')"
		),
		"42,17,0"
	);
}

#[test]
fn a_binding_added_is_read_back_and_replaced_by_a_second_add() {
	let f = fixture();
	f.run("getCore():reinitKeyMaps() getCore():addKeyBinding('Jump', 57, 0, false, false, false)");
	assert_eq!(f.number("return getCore():getKey('Jump')"), 57.0);
	f.run("getCore():addKeyBinding('Jump', 50, 49, false, false, false)");
	assert_eq!(
		f.text("return getCore():getKey('Jump') .. ',' .. getCore():getAltKey('Jump')"),
		"50,49"
	);
	assert_eq!(f.number("return getCore():getKey('Unknown')"), 0.0);
	assert_eq!(f.text("return tostring(getCore():isKey('Jump', 49))"), "true");
	f.run("getCore():reinitKeyMaps()");
	assert_eq!(f.number("return getCore():getKey('Jump')"), 0.0);
}

#[test]
fn a_key_held_in_the_sample_reads_down_by_code_and_by_binding_and_a_text_box_blanks_it() {
	let f = fixture();
	f.run("getCore():addKeyBinding('Jump', 36, 0, false, false, false)");
	f.client().input.host.borrow_mut().press_key(36);
	let sample = f.client().input.host.borrow_mut().sample();
	f.client().input.keyboard.borrow_mut().refresh(&sample.keys_down);
	assert_eq!(
		f.text(
			"return tostring(isKeyDown(36)) .. tostring(isKeyDown('Jump')) .. tostring(isKeyPressed(36))"
		),
		"truetruetrue"
	);
	assert_eq!(
		f.text("return tostring(GameKeyboard.isKeyDownRaw(36)) .. tostring(wasKeyDown(36))"),
		"truefalse"
	);
	f.run("local box = UITextBox2.new(nil, 0, 0, 100, 20, 'x', false) box:focus()");
	assert_eq!(
		f.text("return tostring(isKeyDown(36)) .. tostring(GameKeyboard.isKeyDownRaw(36))"),
		"falsetrue"
	);
}

#[test]
fn a_shift_variant_of_a_binding_wins_while_shift_is_held() {
	let f = fixture();
	f.run("getCore():addKeyBinding('Plain', 36, 0, false, false, false) getCore():addKeyBinding('Shifted', 36, 0, true, false, false)");
	f.client().input.host.borrow_mut().press_key(36);
	f.client().input.host.borrow_mut().press_key(42);
	let sample = f.client().input.host.borrow_mut().sample();
	f.client().input.keyboard.borrow_mut().refresh(&sample.keys_down);
	assert_eq!(f.text("return tostring(isKeyDown('Plain')) .. tostring(isKeyDown('Shifted')) .. tostring(isShiftKeyDown())"), "falsetruetrue");
}

#[test]
fn the_pointer_getters_follow_set_mouse_xy_and_the_split_rectangles_follow_the_player_count() {
	let f = fixture();
	f.run("setMouseXY(333, 444)");
	assert_eq!(
		f.text(
			"return getMouseX() .. ',' .. getMouseY() .. ',' .. getMouseXScaled() .. ',' .. Mouse.getX()"
		),
		"333,444,333,333"
	);
	assert_eq!(
		f.text(
			"return getPlayerScreenLeft(1) .. ',' .. getPlayerScreenWidth(1) .. ',' .. getPlayerScreenTop(2)"
		),
		"640,1280,360"
	);
	f.client().input.active_players.set(2);
	assert_eq!(f.text("return getPlayerScreenLeft(1) .. ',' .. getPlayerScreenWidth(1) .. ',' .. getPlayerScreenHeight(0)"), "640,640,720");
	assert_eq!(f.number("return getNumActivePlayers()"), 2.0);
}

#[test]
fn the_double_click_numbers_and_test_are_those_of_the_spec() {
	assert_eq!(
		eval("return UIManager.getDoubleClickDist() .. ',' .. UIManager.getDoubleClickInterval()"),
		"5,500"
	);
	let f = fixture();
	f.client().now_ms.set(1000.0);
	assert_eq!(f.text("return tostring(UIManager.isDoubleClick(10, 10, 15, 10, 600)) .. tostring(UIManager.isDoubleClick(10, 10, 16, 10, 600)) .. tostring(UIManager.isDoubleClick(10, 10, 12, 10, 400))"), "truefalsefalse");
}

#[test]
fn the_empty_controller_slots_answer_as_with_no_controller() {
	let f = fixture();
	assert_eq!(f.text("return getControllerCount() .. tostring(isControllerConnected(0)) .. tostring(isJoypadConnected(0)) .. getControllerGUID(3) .. getButtonCount(0)"), "16falsefalse???0");
	assert_eq!(f.text("return tostring(wasMouseActiveMoreRecentlyThanJoypad()) .. getJoypadMovementAxisX(0) .. tostring(isJoypadDown(0))"), "true0false");
}

#[test]
fn the_performance_settings_clamp_and_report_the_spec_defaults() {
	let f = fixture();
	assert_eq!(f.text("local p = getPerformance() return p:getFramerate() .. ',' .. p:getViewConeOpacity() .. ',' .. p:getLightingFPS() .. ',' .. tostring(p:isFramerateUncapped())"), "60,3,15,false");
	f.run("local p = getPerformance() p:setViewConeOpacity(9) p:setFogQuality(7) p:setPuddlesQuality(5) p:setLightingFPS(0) p:setWaterQuality(9)");
	assert_eq!(f.text("local p = getPerformance() return p:getViewConeOpacity() .. ',' .. p:getFogQuality() .. ',' .. p:getPuddlesQuality() .. ',' .. p:getLightingFPS() .. ',' .. p:getWaterQuality()"), "5,2,0,1,9");
}

#[test]
fn a_text_box_keeps_the_text_the_lua_set_and_its_limits() {
	let f = fixture();
	f.run("BOX = UITextBox2.new(nil, 0, 0, 100, 20, 'start', false) BOX:setMaxTextLength(3) BOX:setForceUpperCase(true)");
	assert_eq!(
		f.text(
			"return BOX:getText() .. ',' .. BOX:getCursorPos() .. ',' .. tostring(BOX:isFocused())"
		),
		"start,5,false"
	);
	assert_eq!(f.text("BOX:focus() return tostring(BOX:isFocused())"), "true");
	assert_eq!(f.text("BOX:unfocus() return tostring(BOX:isFocused())"), "false");
}
