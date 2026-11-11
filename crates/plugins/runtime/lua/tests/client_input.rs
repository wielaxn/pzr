//! The client's input through the real install's Lua, headless (interface step U4; harness `ui_input` runs the oracle's probes, these are the order and
//! capture rules in small): the key events of a tap and a hold, the order of the mouse events after the interface, capture on press, the wheel, the key
//! hooks, and the controller bindings with the install's enum members. Needs the install named in `.local/config.toml` and the API list; without them the
//! test says so and passes.

use pz_lua_api::{ClientStart, DEFAULT_SURFACE_LIST, LuaHost};
use pz_probe_kit::config::{oracle_install, repo_root};

const FRAME_MS: f64 = 1000.0 / 60.0;
/// The frames the menu runs before a test starts.
const SETTLE_FRAMES: u32 = 30;

struct Menu {
	host: LuaHost,
	frame: u32,
}

fn booted() -> Option<Menu> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(DEFAULT_SURFACE_LIST).is_file() {
		eprintln!("skipped: no API list at {DEFAULT_SURFACE_LIST}");
		return None;
	}
	let host =
		LuaHost::boot_client(&install, None, &ClientStart::default()).expect("the client boots");
	let mut menu = Menu {
		host,
		frame: 0,
	};
	menu.run(SETTLE_FRAMES);
	Some(menu)
}

impl Menu {
	fn run(
		&mut self,
		frames: u32,
	) {
		for _ in 0..frames {
			self.frame += 1;
			self.host.run_menu_frame(f64::from(self.frame) * FRAME_MS).expect("a frame runs");
		}
	}

	fn lua(
		&self,
		chunk: &str,
	) {
		self.host.lua().exec(chunk, "=test").unwrap_or_else(|e| panic!("{e}"));
	}

	fn text(
		&self,
		chunk: &str,
	) -> String {
		let values = self.host.lua().eval(chunk, "=test").unwrap_or_else(|e| panic!("{e}"));
		values.first().and_then(|v| v.as_text()).unwrap_or_default()
	}

	fn input(
		&self,
		change: impl FnOnce(&mut pz_ui::HostInput),
	) {
		self.host.with_input(change);
	}

	/// Starts recording the events of a list into `LOG`, one entry each with its first argument.
	fn record(
		&self,
		names: &[&str],
	) {
		let list = names.iter().map(|n| format!("'{n}'")).collect::<Vec<_>>().join(",");
		self.lua(&format!(
			"LOG = {{}} for _, n in ipairs({{{list}}}) do Events[n].Add(function(a, b) LOG[#LOG + 1] = n .. '(' .. tostring(a) .. (b and (',' .. tostring(b)) or '') .. ')' end) end"
		));
	}

	fn log(&self) -> String {
		self.text("return table.concat(LOG, ' ')")
	}
}

#[test]
fn a_tap_fires_the_press_event_at_the_press_the_repeat_while_held_and_the_key_press_event_at_the_release()
 {
	let Some(mut menu) = booted() else {
		return;
	};
	menu.record(&[
		"OnKeyStartPressed",
		"OnKeyPressed",
		"OnKeyKeepPressed",
		"OnCustomUIKey",
		"OnCustomUIKeyPressed",
		"OnCustomUIKeyReleased",
	]);
	menu.input(|input| input.press_key(36));
	menu.run(3);
	menu.input(|input| input.release_key(36));
	menu.run(2);
	assert_eq!(
		menu.log(),
		"OnKeyStartPressed(36) OnCustomUIKeyPressed(36) OnKeyKeepPressed(36) OnKeyKeepPressed(36) OnKeyPressed(36) OnCustomUIKey(36) OnCustomUIKeyReleased(36)"
	);
}

#[test]
fn an_eaten_key_swallows_its_release_and_the_switch_silences_only_the_three_key_events() {
	let Some(mut menu) = booted() else {
		return;
	};
	menu.record(&["OnKeyStartPressed", "OnKeyPressed", "OnCustomUIKey"]);
	menu.input(|input| input.press_key(36));
	menu.run(2);
	menu.lua("GameKeyboard.eatKeyPress(36)");
	menu.input(|input| input.release_key(36));
	menu.run(2);
	assert_eq!(menu.log(), "OnKeyStartPressed(36)");
	menu.lua("LOG = {} doKeyPress(false)");
	menu.input(|input| input.press_key(37));
	menu.run(2);
	menu.input(|input| input.release_key(37));
	menu.run(2);
	assert_eq!(menu.log(), "OnCustomUIKey(37)");
}

#[test]
fn a_root_that_wants_keys_and_consumes_one_keeps_the_event_from_the_lua() {
	let Some(mut menu) = booted() else {
		return;
	};
	menu.lua(
		"HOOKED = {} local p = ISPanel:new(0, 0, 10, 10) p:initialise() p:instantiate() p:setWantKeyEvents(true) \
		 p.onKeyPress = function(self, k) HOOKED[#HOOKED + 1] = 'press' .. k end p.isKeyConsumed = function(self, k) return k == 36 end p:addToUIManager() PANEL = p",
	);
	menu.run(2);
	menu.record(&["OnKeyStartPressed"]);
	menu.input(|input| {
		input.press_key(36);
		input.press_key(37);
	});
	menu.run(2);
	assert_eq!(menu.text("return table.concat(HOOKED, ',')"), "press36,press37");
	assert_eq!(menu.log(), "OnKeyStartPressed(37)");
}

#[test]
fn a_press_on_a_panel_that_consumes_it_gives_no_world_click_but_the_held_frames_still_fire() {
	let Some(mut menu) = booted() else {
		return;
	};
	menu.lua("local p = ISPanel:new(100, 100, 200, 200) p:initialise() p:instantiate() p:addToUIManager() p.onFocus = function() end PANEL = p");
	menu.run(2);
	menu.record(&["OnMouseDown", "OnMouseUp", "OnKeyStartPressed", "OnKeyKeepPressed"]);
	menu.input(|input| input.move_pointer(150.0, 150.0));
	menu.run(2);
	menu.input(|input| input.press_button(0));
	menu.run(3);
	menu.input(|input| input.release_button(0));
	menu.run(2);
	assert_eq!(menu.log(), "OnKeyKeepPressed(10000) OnKeyKeepPressed(10000)");
}

#[test]
fn a_capturing_panel_gets_the_press_and_the_release_wherever_the_pointer_is() {
	let Some(mut menu) = booted() else {
		return;
	};
	menu.lua(
		"CAP = {} local p = ISPanel:new(100, 100, 50, 50) p:initialise() p:instantiate() p:addToUIManager() p:setAlwaysOnTop(true) p:setCapture(true) \
		 p.onFocus = function() end p.onMouseDown = function(self, x, y) CAP[#CAP + 1] = 'down' .. math.floor(x) .. ',' .. math.floor(y) return true end \
		 p.onMouseUp = function(self, x, y) CAP[#CAP + 1] = 'up' .. math.floor(x) .. ',' .. math.floor(y) return true end PANEL = p",
	);
	menu.run(2);
	assert_eq!(menu.text("return tostring(UIManager.isModalVisible())"), "true");
	menu.input(|input| input.move_pointer(600.0, 400.0));
	menu.run(2);
	menu.input(|input| input.press_button(0));
	menu.run(3);
	menu.input(|input| input.release_button(0));
	menu.run(2);
	assert_eq!(menu.text("return table.concat(CAP, ' ')"), "down500,300 up500,300");
	menu.lua("PANEL:setCapture(false)");
	assert_eq!(menu.text("return tostring(UIManager.isModalVisible())"), "false");
}

#[test]
fn the_wheel_reaches_the_element_under_the_pointer_and_the_event_always_fires() {
	let Some(mut menu) = booted() else {
		return;
	};
	menu.lua(
		"WHEEL = {} local p = ISPanel:new(100, 100, 200, 200) p:initialise() p:instantiate() p:addToUIManager() p:setAlwaysOnTop(true) \
		 p.onMouseWheel = function(self, d) WHEEL[#WHEEL + 1] = d return true end PANEL = p",
	);
	menu.run(2);
	menu.record(&["OnMouseWheel"]);
	menu.input(|input| input.move_pointer(150.0, 150.0));
	menu.run(2);
	menu.input(|input| input.turn_wheel(1));
	menu.run(2);
	assert_eq!(menu.text("return table.concat(WHEEL, ',')"), "-1");
	assert_eq!(menu.log(), "OnMouseWheel(1)");
}

#[test]
fn the_install_s_enum_members_are_the_objects_the_bindings_hand_out() {
	let Some(menu) = booted() else {
		return;
	};
	assert_eq!(
		menu.text("local c = CharacterJoypadButtonBinding.findBindings(JoypadButton.B) return #c .. ',' .. tostring(c[1])"),
		"6,Sprint"
	);
	assert_eq!(menu.text("return tostring(CharacterJoypadButtonBinding.fromString('Aim'):getJoypadAxis2d() == JoypadAxis2d.RightStick)"), "true");
	assert_eq!(
		menu.text("return JoypadButton.A:getNameTranslationKey()"),
		"UI_optionscreen_gamepad_JoypadButton_name_A"
	);
	assert_eq!(menu.text("return tostring(Keyboard.KEY_J) .. ',' .. getKeyName(Keyboard.KEY_LCONTROL) .. ',' .. getKeyName(Mouse.LMB)"), "36,Left Control,Left Click");
}

#[test]
fn the_default_bindings_the_lua_builds_hold_the_mouse_for_attack_and_the_wasd_keys() {
	let Some(menu) = booted() else {
		return;
	};
	assert_eq!(
		menu.text("return getCore():getKey('Attack/Click') .. ',' .. getCore():getKey('Forward') .. ',' .. getCore():getKey('Backward')"),
		"10000,17,31"
	);
}
