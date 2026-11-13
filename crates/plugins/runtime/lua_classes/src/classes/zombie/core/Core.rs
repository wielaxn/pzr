//! The Lua class `zombie.core.Core`: the game's core object (`getCore()`): the window, the options and the version.
//!
//! The window size, the version texts and, through the option members (`support/client/option_*_members.rs`), the options of `options.ini`
//! with the file calls (spec/ui/options.md).

use std::rc::Rc;

use pz_lua::{ClassDef, Return, Value};

use crate::support::client::config_option_members::with_listing_members;
use crate::support::client::core_flag_members::with_core_flag_members;
use crate::support::client::flow_members::with_flow_members;
use crate::support::client::key_binding_members::with_key_binding_members;
use crate::support::client::option_file_members::with_option_file_members;
use crate::support::client::option_members::with_option_members;
use crate::support::client::option_special_members::with_special_option_members;
use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.core.Core";
const CLASS_NAME: &str = "Core";
/// `getVersion()`: the version text of the pinned build (spec/ui/options.md O8; oracle: `version.txt`).
const VERSION_TEXT: &str = "42.22.0 e013dbb529";
/// `getVersionNumber()` (O8).
const VERSION_NUMBER_TEXT: &str = "42.22";
/// `getBulletVersion()`: the version of the physics library (spec/ui/core-and-misc-api.md N4).
const PHYSICS_VERSION_TEXT: &str = "1.0.0.28";
/// The world zoom levels in percent, in the order the options screen lists them (spec/ui/core-and-misc-api.md N4, scaling S14).
const DEFAULT_ZOOM_LEVELS: [u32; 10] = [250, 225, 200, 175, 150, 125, 100, 75, 50, 25];

/// The one core object: `getCore()` and `Core.getInstance()` answer it.
pub fn core_object() -> Return {
	object(CLASS_NAME, 0)
}

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let class = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getInstance", &[], CLASS_NAME, |_| Ok(core_object()))
		.method("getScreenWidth", &[], "int", |c| {
			Ok(Return::Int(i64::from(c.state.screen.get().0)))
		})
		.method("getScreenHeight", &[], "int", |c| {
			Ok(Return::Int(i64::from(c.state.screen.get().1)))
		})
		.method("getOptionFontSizeReal", &[], "int", |c| {
			Ok(Return::Int(i64::from(c.state.font_size_level())))
		})
		// pzr:dev D163 the platform queries answer as the oracle's Linux desktop did (texture compression offered); the stock asks the graphics card
		.method("allowOptionTextureCompression", &[], "boolean", |_| Ok(Return::Bool(true)))
		.method("getDefaultZoomLevels", &[], "ArrayList", |c| {
			let levels =
				DEFAULT_ZOOM_LEVELS.iter().map(|level| Value::Number(f64::from(*level))).collect();
			Ok(c.state.lists.make("ArrayList", levels))
		})
		.method("getVersion", &[], "String", |_| Ok(Return::Text(VERSION_TEXT.to_string())))
		.method("getVersionNumber", &[], "String", |_| {
			Ok(Return::Text(VERSION_NUMBER_TEXT.to_string()))
		})
		.method("getBulletVersion", &[], "String", |_| {
			Ok(Return::Text(PHYSICS_VERSION_TEXT.to_string()))
		});
	let class = with_key_binding_members(class);
	let class = with_option_members(class);
	let class = with_special_option_members(class);
	let class = with_listing_members(class);
	let class = with_core_flag_members(class);
	let class = with_flow_members(class);
	with_option_file_members(class).build()
}
