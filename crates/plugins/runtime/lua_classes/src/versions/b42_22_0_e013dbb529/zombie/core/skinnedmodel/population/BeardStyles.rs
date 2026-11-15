//! The Lua class `zombie.core.skinnedmodel.population.BeardStyles`: the install's list of beard styles (spec/data/hair-voice.md B2).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return, Value};

use crate::support::client::state_class::{Cx, StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::TEXT;

pub const LONG_NAME: &str = "zombie.core.skinnedmodel.population.BeardStyles";
const CLASS_NAME: &str = "BeardStyles";
const STYLE_CLASS: &str = "BeardStyle";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.static_fn("getInstance", &[], "BeardStyles", |_| Ok(object(CLASS_NAME, 0)))
		.method("FindStyle", &[TEXT], "BeardStyle", find)
		.method("getAllStyles", &[], "ArrayList", all)
		.build()
}

/// Reads the install's styles the first time a style is asked for.
fn load(c: &Cx<'_, '_, ClientState>) {
	let install = c.state.install.borrow().clone();
	c.state.hair_styles.borrow_mut().load_once(install.as_deref());
}

/// B2: the first style that goes by the name; nil when none does.
fn find(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	load(c);
	let name = c.text(0).unwrap_or_default().to_owned();
	let found = c.state.hair_styles.borrow().find_beard(&name);
	Ok(found.map_or(Return::Null, |at| c.state.beard_style_objects.make(STYLE_CLASS, at)))
}

/// The styles in list order.
fn all(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	load(c);
	let count = c.state.hair_styles.borrow().beard_count();
	let mut objects: Vec<Value> = Vec::with_capacity(count);
	for at in 0..count {
		let Return::Object {
			bits,
			..
		} = c.state.beard_style_objects.make(STYLE_CLASS, at)
		else {
			continue;
		};
		objects.push(
			c.lua().make_object(bits, STYLE_CLASS).map_err(|why| Exception(why.to_string()))?,
		);
	}
	Ok(c.state.lists.make("ArrayList", objects))
}
