//! The Lua class `zombie.characters.skills.PerkFactory`: the display names of the perks. spec/data/translations.md L6: every `loadFiles` resets the
//! name of a perk from the key `IGUI_perks_<perk id>`, so the name is in the language in force.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::class;

pub const LONG_NAME: &str = "zombie.characters.skills.PerkFactory";
pub const CLASS_NAME: &str = "PerkFactory";
/// The start of the key of a perk's name.
const PERK_NAME_KEY: &str = "IGUI_perks_";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getPerkName", &[class("Perk")], "String", |c| {
			let Some(perk) = c.constant_text(0) else {
				return Ok(Return::Null);
			};
			let key = format!("{PERK_NAME_KEY}{perk}");
			let name = c.state.texts.borrow().get_text(&key, &[]);
			Ok(name.map_or(Return::Null, Return::Text))
		})
		.build()
}
