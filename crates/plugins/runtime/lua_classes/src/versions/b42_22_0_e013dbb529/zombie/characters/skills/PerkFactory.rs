//! The Lua class `zombie.characters.skills.PerkFactory`: the perk list (`PerkList`, filled at install, `support/perk_facts.rs`) and the display names of
//! the perks. spec/data/translations.md L6: every `loadFiles` resets the name of a perk from its key, so the name is in the language in force.

use std::rc::Rc;

use pz_actors::perks::Perk;
use pz_lua::{ClassDef, Return, Value};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{TEXT, class};
use crate::support::perk_facts::{PERK_FACTS, fact_of, member_object};

pub const LONG_NAME: &str = "zombie.characters.skills.PerkFactory";
pub const CLASS_NAME: &str = "PerkFactory";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getPerkName", &[class("Perk")], "String", |c| {
			let Some(perk) = skill_arg(c) else {
				return Ok(Return::Null);
			};
			let name = c.state.texts.borrow().get_text(fact_of(perk).name_key, &[]);
			Ok(name.map_or(Return::Null, Return::Text))
		})
		.static_fn("getPerk", &[class("Perk")], "Perk", |c| {
			Ok(skill_arg(c).and_then(|_| c.value(0)).map_or(Return::Null, Return::Value))
		})
		.static_fn("getPerkFromName", &[TEXT], "Perk", |c| {
			let found = c.text(0).and_then(|wanted| perk_named(c, wanted));
			Ok(found.map_or(Return::Null, Return::Value))
		})
		// pzr:dev D1020 `init` and `Reset` change nothing: the list is made at install and skills are fixed data
		.static_fn("init", &[], "void", |_| Ok(Return::Void))
		.static_fn("Reset", &[], "void", |_| Ok(Return::Void))
		.build()
}

/// The skill whose display name in the language in force is `wanted`.
fn perk_named(
	c: &Cx<'_, '_, ClientState>,
	wanted: &str,
) -> Option<Value> {
	let texts = c.state.texts.borrow();
	let found = PERK_FACTS
		.iter()
		.find(|fact| texts.get_text(fact.name_key, &[]).as_deref() == Some(wanted))?;
	member_object(c.lua(), found.id)
}

/// The skill given as argument 0, when it is one of the 42 of the list.
fn skill_arg(c: &Cx<'_, '_, ClientState>) -> Option<Perk> {
	Perk::from_id(&c.constant_text(0)?)
}
