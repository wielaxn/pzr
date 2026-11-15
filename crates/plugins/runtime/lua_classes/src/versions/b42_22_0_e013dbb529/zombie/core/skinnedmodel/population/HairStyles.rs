//! The Lua class `zombie.core.skinnedmodel.population.HairStyles`: the install's lists of male and female hair styles (spec/data/hair-voice.md H4 to H6).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return, Value};

use crate::support::client::hair_book::StyleRef;
use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::TEXT;

pub const LONG_NAME: &str = "zombie.core.skinnedmodel.population.HairStyles";
pub const CLASS_NAME: &str = "HairStyles";
const STYLE_CLASS: &str = "HairStyle";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let style = ParamType::Class(STYLE_CLASS.to_string());
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("FindMaleStyle", &[TEXT], "HairStyle", |c| find(c, false))
		.method("FindFemaleStyle", &[TEXT], "HairStyle", |c| find(c, true))
		.method("getAllMaleStyles", &[], "ArrayList", |c| all(c, false))
		.method("getAllFemaleStyles", &[], "ArrayList", |c| all(c, true))
		.method("getAlternateForHat", &[style, TEXT], "HairStyle", alternate_for_hat)
		.build()
}

/// The object for a style of a list.
fn style_object(
	c: &Cx<'_, '_, ClientState>,
	at: StyleRef,
) -> Return {
	c.state.hair_style_objects.make(STYLE_CLASS, at)
}

/// Reads the install's hair styles the first time a style is asked for.
fn load(c: &Cx<'_, '_, ClientState>) {
	let install = c.state.install.borrow().clone();
	c.state.hair_styles.borrow_mut().load_once(install.as_deref());
}

/// H6: the first style of a sex that goes by the name; nil when none does.
fn find(
	c: &Cx<'_, '_, ClientState>,
	female: bool,
) -> Result<Return, Exception> {
	load(c);
	let name = c.text(0).unwrap_or_default().to_owned();
	let found = c.state.hair_styles.borrow().find(female, &name);
	Ok(found.map_or(Return::Null, |at| style_object(c, at)))
}

/// H4: the styles of a sex in list order.
fn all(
	c: &Cx<'_, '_, ClientState>,
	female: bool,
) -> Result<Return, Exception> {
	load(c);
	let count = c.state.hair_styles.borrow().count(female);
	let mut objects: Vec<Value> = Vec::with_capacity(count);
	for index in 0..count {
		let made = style_object(
			c,
			StyleRef {
				female,
				index,
			},
		);
		let Return::Object {
			bits,
			..
		} = made
		else {
			continue;
		};
		objects.push(
			c.lua().make_object(bits, STYLE_CLASS).map_err(|why| Exception(why.to_string()))?,
		);
	}
	Ok(c.state.lists.make("ArrayList", objects))
}

/// H5: the style shown under a hat of a category.
fn alternate_for_hat(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	load(c);
	let own = c
		.object_raw(0)
		.and_then(|raw| c.state.hair_style_objects.peek(raw, |at| *at))
		.ok_or_else(|| Exception("the hair style is not one of this client".to_string()))?;
	let category = c.text(1).unwrap_or_default().to_owned();
	let found = c.state.hair_styles.borrow().alternate_for_hat(own, &category);
	Ok(found.map_or(Return::Null, |at| style_object(c, at)))
}
