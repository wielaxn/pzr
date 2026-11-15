//! The Lua class `zombie.core.GameMode`: the game modes of the new-game screen (and of `getCore():getGameMode()`). A mode prints as its name; its title and
//! description are translation keys, its thumbnail a picture of the interface and its video a file of `media/videos`, all named after the mode
//! (oracle: `tests/oracle/ui/probes/U6_game_modes.lua`, run `u6-gamemodes`).

use std::rc::Rc;

use pz_lua::{ClassDef, Constant, Exception, Return, Value};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.core.GameMode";
pub const CLASS_NAME: &str = "GameMode";

/// The modes the oracle listed, as the constant of the class table and the name the mode prints as.
pub const STANDARD_MODES: [(&str, &str); 11] = [
	("APOCALYPSE", "Apocalypse"),
	("OUTBREAK", "Outbreak"),
	("RISING", "Rising"),
	("EXTINCTION", "Extinction"),
	("SANDBOX", "Sandbox"),
	("CHALLENGES", "Challenges"),
	("MULTIPLAYER", "Multiplayer"),
	("TUTORIAL", "Tutorial"),
	("TWENTY_HEIGHT_MINUTES_LATER", "28 Minutes Later"),
	("WINTER_IS_COMING", "Winter is Coming"),
	("TOP_OF_THE_WORLD", "Top Of The World"),
];
const TITLE_KEY_PREFIX: &str = "UI_NewGame_";
const DESCRIPTION_KEY_SUFFIX: &str = "_desc";
const THUMBNAIL_FOLDER: &str = "media/ui/playstyleIcons/";
const THUMBNAIL_ENDING: &str = ".png";
const VIDEO_ENDING: &str = ".bik";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The name a mode object prints as.
fn mode_name(c: &Cx<'_, '_, ClientState>) -> Result<String, Exception> {
	let fail = || Exception("the object is not a game mode".to_string());
	let bits = c.call().this.ok_or_else(fail)?;
	let this = c.lua().make_object(bits, CLASS_NAME).map_err(|why| Exception(why.to_string()))?;
	let Ok(Value::Function(tostring)) = c.lua().globals().get_str("tostring") else {
		return Err(fail());
	};
	let printed = tostring.call(&[this]).map_err(|why| Exception(why.to_string()))?;
	printed.first().and_then(Value::as_text).ok_or_else(fail)
}

fn derived(
	c: &Cx<'_, '_, ClientState>,
	make: impl Fn(&str) -> String,
) -> Result<Return, Exception> {
	Ok(Return::Text(make(&mode_name(c)?)))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let mut class = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("toString", &[], "String", |c| Ok(Return::Text(mode_name(c)?)))
		.method("getTitle", &[], "String", |c| derived(c, |n| format!("{TITLE_KEY_PREFIX}{n}")))
		.method("getDescription", &[], "String", |c| {
			derived(c, |n| format!("{TITLE_KEY_PREFIX}{n}{DESCRIPTION_KEY_SUFFIX}"))
		})
		.method("getThumbnail", &[], "String", |c| {
			derived(c, |n| format!("{THUMBNAIL_FOLDER}{n}{THUMBNAIL_ENDING}"))
		})
		.method("getVideo", &[], "String", |c| derived(c, |n| format!("{n}{VIDEO_ENDING}")));
	for (constant, name) in STANDARD_MODES {
		class = class.constant(
			constant,
			Constant::JavaValue {
				class: Some(CLASS_NAME.to_string()),
				text: name.to_string(),
			},
		);
	}
	class.build()
}
