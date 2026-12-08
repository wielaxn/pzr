//! The accessors of `Core` that do more than read or write one option as it is (spec/ui/options.md O7, O8, O9): the getters that do not
//! return the stored value, the colours, one slot of a per-player list, the controllers and the options that live only in memory.

use pz_data::text_number::double_text;
use pz_lua::{ParamType, Return, Value};

use super::ClientState;
use super::colour_objects::{COLOR_INFO_CLASS, make_colour, rgba_arg};
use super::option_members::{button_style_label, change_option};
use super::state_class::{StateClass, nothing};
use crate::support::params::{BOOLEAN, INT, TEXT, class as class_param};

/// The colour options: the getter, the setter and the key (O7). The alpha is not stored; a getter answers alpha 1.
const COLOR_ACCESSORS: [(&str, &str, &str); 7] = [
	("getGoodHighlitedColor", "setGoodHighlitedColor", "goodHighlightColor"),
	("getBadHighlitedColor", "setBadHighlitedColor", "badHighlightColor"),
	("getObjectHighlitedColor", "setObjectHighlitedColor", "objHighlightColor"),
	("getTargetColor", "setTargetColor", "targetColor"),
	("getNoTargetColor", "setNoTargetColor", "noTargetColor"),
	("getWorldItemHighlightColor", "setWorldItemHighlightColor", "worldItemHighlightColor"),
	// pzr:dev D119 the multiplayer text colour is white until one is chosen; the stock picks a random bright colour once when none is stored
	("getMpTextColor", "setMpTextColor", "mpTextColor"),
];

/// What `getIsoCursorAlpha` answers for the option `iso_cursor` 0 to 6 (O8; measured).
const ISO_CURSOR_ALPHA: [f32; 7] = [0.0, 0.05, 0.1, 0.15, 0.3, 0.5, 0.75];
/// What `getIgnoreProneZombieRange` answers for the option `ignoreProneZombieRange` 1 to 5 (O8; measured).
const IGNORE_PRONE_RANGE: [f32; 5] = [-1.0, 1.5, 2.0, 2.5, 3.0];
/// What `getScreenFilter` answers for the options `nearest` and `linear` (O7).
const SCREEN_FILTER_NEAREST: i64 = 9728;
const SCREEN_FILTER_LINEAR: i64 = 9729;
/// The fixed answers of the getters that ignore the stored value (O8, quirk Q207).
const RELOAD_DIFFICULTY: i64 = 2;
/// The sound options are whole numbers 0 to 10 and the engine's volume is a tenth of them (O7).
const VOLUME_STEPS: f32 = 10.0;
/// How many players have a slot in a per-player list (`autozoom`, `singleContextMenu`).
const PLAYER_SLOTS: usize = 4;
/// The word that marks a simple-clothing choice 2 and 3 (O8): 1 none, 2 zombies only, 3 everyone.
const SIMPLE_CLOTHING_ZOMBIES: i64 = 2;
const SIMPLE_CLOTHING_ALL: i64 = 3;

/// Adds the special accessors to `Core`.
pub fn with_special_option_members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	let class = with_derived_getters(class);
	let class = with_colours(class);
	let class = with_player_lists(class);
	with_memory_options(with_controllers(class))
}

/// The frame rates the options screen's list offers, by the index `setFramerate` takes (spec/ui/boot-and-flow.md B20): 1 is "uncapped".
const FRAME_RATE_LIST: [i32; 14] = [60, 244, 240, 165, 144, 120, 95, 90, 75, 60, 55, 45, 30, 24];
/// The index of "uncapped" in that list.
const UNCAPPED_INDEX: i64 = 1;

fn with_derived_getters(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("getPerfSkyboxOnLoad", &[], "int", |c| {
			Ok(Return::Int(c.state.options.borrow().at_load("perfSkybox").parse().unwrap_or(0)))
		})
		.method("getPerfPuddlesOnLoad", &[], "int", |c| {
			Ok(Return::Int(c.state.options.borrow().at_load("perfPuddles").parse().unwrap_or(0)))
		})
		.method("getPerfReflectionsOnLoad", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.options.borrow().at_load("bPerfReflections") == "true"))
		})
		.method("setFramerate", &[INT], "void", |c| {
			let index = c.int(0);
			let rate = usize::try_from(index - 1).ok().and_then(|at| FRAME_RATE_LIST.get(at));
			if let Some(rate) = rate {
				c.state.performance.frame_rate.set(*rate);
				c.state.performance.uncapped.set(index == UNCAPPED_INDEX);
			}
			nothing()
		})
		// the zoom levels and the zoom switch are read again when a world is shown; the menu has no camera to tell
		.method("zoomLevelsChanged", &[], "void", |_| nothing())
		.method("zoomOptionChanged", &[BOOLEAN], "void", |_| nothing())
		.method("getIsoCursorAlpha", &[], "float", |c| {
			let step = c.state.options.borrow().whole("iso_cursor");
			Ok(Return::Float(at(&ISO_CURSOR_ALPHA, step, 0)))
		})
		.method("getIgnoreProneZombieRange", &[], "float", |c| {
			let step = c.state.options.borrow().whole("ignoreProneZombieRange");
			Ok(Return::Float(at(&IGNORE_PRONE_RANGE, step, 1)))
		})
		.method("isOptionSimpleClothingTextures", &[BOOLEAN], "boolean", |c| {
			let choice = c.state.options.borrow().whole("simpleClothingTextures");
			let is_zombie = c.bool(0);
			Ok(Return::Bool(match choice {
				SIMPLE_CLOTHING_ALL => true,
				SIMPLE_CLOTHING_ZOMBIES => is_zombie,
				_ => false,
			}))
		})
		.method("getScreenFilter", &[], "int", |c| {
			// the OpenGL constants of the two filters (O7)
			let linear = c.state.options.borrow().value("screenFilter") == "linear";
			Ok(Return::Int(if linear {
				SCREEN_FILTER_LINEAR
			} else {
				SCREEN_FILTER_NEAREST
			}))
		})
		.method("getOptionReloadDifficulty", &[], "int", |_| Ok(Return::Int(RELOAD_DIFFICULTY)))
		.method("isOptionProgressBar", &[], "boolean", |_| Ok(Return::Bool(true)))
		.method("getOptionTextureCompression", &[], "boolean", |c| {
			// the stored flag and the build's "allowed" test, which answers yes here (D163)
			Ok(Return::Bool(c.state.options.borrow().flag("textureCompression")))
		})
		.method("getOptionUsePhysicsHitReaction", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.options.borrow().flag("usePhysicsHitReaction")))
		})
		.method("getRealOptionSoundVolume", &[], "float", |c| {
			let step = c.state.options.borrow().whole("soundVolume");
			Ok(Return::Float(step as f32 / VOLUME_STEPS))
		})
		.method("getOptionVoiceRecordDevice", &[], "int", |_| {
			// no record device is listed (`VoiceManager.RecordDevices`), so the stored name is never found: 0
			Ok(Return::Int(0))
		})
		.method("setOptionVoiceRecordDevice", &[INT], "void", |_| nothing())
		.method("setOptionVoiceEnable", &[BOOLEAN], "void", |c| {
			change_option(c, "voiceEnable", &c.bool(0).to_string())
		})
		.method("setOptionVoiceEnable", &[BOOLEAN, BOOLEAN], "void", |c| {
			change_option(c, "voiceEnable", &c.bool(0).to_string())
		})
		.method("getOptionControllerButtonStyleString", &[], "String", |c| {
			let style = c.state.options.borrow().whole("controllerButtonStyle");
			Ok(Return::Text(button_style_label(style)))
		})
}

/// The entry of a table for an option number that counts from `first`; the first entry for a number out of range.
fn at(
	table: &[f32],
	number: i64,
	first: i64,
) -> f32 {
	usize::try_from(number - first).ok().and_then(|at| table.get(at)).copied().unwrap_or(table[0])
}

fn with_colours(class: StateClass<ClientState>) -> StateClass<ClientState> {
	let colour = class_param(COLOR_INFO_CLASS);
	COLOR_ACCESSORS.into_iter().fold(class, |class, (getter, setter, key)| {
		class
			.method(getter, &[], COLOR_INFO_CLASS, move |c| {
				let rgba = colour_of(c.state.options.borrow().value(key));
				Ok(make_colour(c.state, COLOR_INFO_CLASS, rgba))
			})
			.method(setter, std::slice::from_ref(&colour), "void", move |c| {
				let rgba = rgba_arg(c, 0)?;
				let text: Vec<String> =
					rgba[..3].iter().map(|channel| double_text(f64::from(*channel))).collect();
				change_option(c, key, &text.join(","))
			})
	})
}

/// The colour the options give a highlighted object of the map (alpha 1).
pub fn object_highlight_colour(state: &ClientState) -> [f32; 4] {
	colour_of(state.options.borrow().value("objHighlightColor"))
}

/// The colour the options give a highlighted item lying on a floor (alpha 1).
pub fn world_item_highlight_colour(state: &ClientState) -> [f32; 4] {
	colour_of(state.options.borrow().value("worldItemHighlightColor"))
}

/// The colour the options give a good moodle's background (alpha 1).
pub fn good_highlight_colour(state: &ClientState) -> [f32; 4] {
	colour_of(state.options.borrow().value("goodHighlightColor"))
}

/// The colour the options give a bad moodle's background (alpha 1).
pub fn bad_highlight_colour(state: &ClientState) -> [f32; 4] {
	colour_of(state.options.borrow().value("badHighlightColor"))
}

/// The colour an option's text stands for: its three numbers and an alpha of 1.
fn colour_of(text: &str) -> [f32; 4] {
	let mut channels = text.split(',').map(|part| part.trim().parse::<f32>().unwrap_or(1.0));
	let mut next = || channels.next().unwrap_or(1.0);
	[next(), next(), next(), 1.0]
}

fn with_player_lists(class: StateClass<ClientState>) -> StateClass<ClientState> {
	[
		("getAutoZoom", "setAutoZoom", "autozoom"),
		("getOptionSingleContextMenu", "setOptionSingleContextMenu", "singleContextMenu"),
	]
	.into_iter()
	.fold(class, |class, (getter, setter, key)| {
		class
			.method(getter, &[INT], "boolean", move |c| {
				let list = c.state.options.borrow().value(key).to_owned();
				Ok(Return::Bool(slot_of(&list, c.int(0)).unwrap_or(false)))
			})
			.method(setter, &[INT, BOOLEAN], "void", move |c| {
				let list = c.state.options.borrow().value(key).to_owned();
				match with_slot(&list, c.int(0), c.bool(1)) {
					Some(changed) => change_option(c, key, &changed),
					None => nothing(),
				}
			})
	})
}

/// The flag of a player's slot in a list text.
fn slot_of(
	list: &str,
	player: i64,
) -> Option<bool> {
	let player = usize::try_from(player).ok().filter(|player| *player < PLAYER_SLOTS)?;
	list.split(',').nth(player).map(|word| word.trim() == "true")
}

/// The list text with a player's slot changed; none for a player without a slot.
fn with_slot(
	list: &str,
	player: i64,
	value: bool,
) -> Option<String> {
	let player = usize::try_from(player).ok().filter(|player| *player < PLAYER_SLOTS)?;
	let mut flags: Vec<String> = list.split(',').map(|word| word.trim().to_owned()).collect();
	flags.resize(PLAYER_SLOTS, "false".to_owned());
	flags[player] = value.to_string();
	Some(flags.join(","))
}

fn with_controllers(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("getOptionActiveController", &[TEXT], "boolean", |c| {
			let guid = c.text(0).unwrap_or_default();
			let list = c.state.options.borrow().value("controller").to_owned();
			Ok(Return::Bool(!guid.is_empty() && list.split(',').any(|active| active == guid)))
		})
		// pzr:dev D201 no controller is fed to the client, so a controller by number has no identity to activate and the call changes nothing
		.method("setOptionActiveController", &[INT, BOOLEAN], "void", |_| nothing())
}

fn with_memory_options(class: StateClass<ClientState>) -> StateClass<ClientState> {
	let object = ParamType::Object;
	class
		.method("getOptionModsEnabled", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.options.borrow().mods_enabled()))
		})
		.method("setOptionModsEnabled", &[BOOLEAN], "void", |c| {
			c.state.options.borrow_mut().set_mods_enabled(c.bool(0));
			nothing()
		})
		.method("getOptionOnStartup", &[TEXT], "Object", |c| {
			let name = c.text(0).unwrap_or_default();
			let value = c.state.options.borrow().on_startup(name).cloned();
			Ok(value.map_or(Return::Null, Return::Value))
		})
		.method("setOptionOnStartup", &[TEXT, object], "void", |c| {
			let name = c.text(0).unwrap_or_default().to_owned();
			let value = c.value(1).unwrap_or(Value::Nil);
			c.state.options.borrow_mut().set_on_startup(&name, value);
			nothing()
		})
		.method("isDefaultOptions", &[], "boolean", |c| {
			Ok(Return::Bool(!c.state.options.borrow().read_from_file()))
		})
}
