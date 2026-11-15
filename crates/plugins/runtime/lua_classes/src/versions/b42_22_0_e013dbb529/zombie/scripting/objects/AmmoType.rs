//! The Lua class `zombie.scripting.objects.AmmoType`: the kind of ammunition a weapon or a magazine takes, named by a resource location (`base:bullets_9mm`).
//! Measured on the stock: tests/oracle/ui/probes/W_wear_ui2.lua, run `wearui2` (it prints as its location, `getItemKey` is the full type of the bullet item
//! and `getTranslationName` the name part).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.scripting.objects.AmmoType";
pub const CLASS_NAME: &str = "AmmoType";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The object for an ammo type of the given location text.
pub fn ammo_type_object(
	state: &ClientState,
	location: &str,
) -> Return {
	let mut known = state.ammo_types.borrow_mut();
	let at = known.iter().position(|text| text == location).unwrap_or_else(|| {
		known.push(location.to_owned());
		known.len() - 1
	});
	object(CLASS_NAME, at as u64)
}

fn location_of(
	state: &ClientState,
	raw: u64,
) -> String {
	state.ammo_types.borrow().get(raw as usize).cloned().unwrap_or_default()
}

/// The full type of the item that is the bullet of a location: the item script whose type name is the location's name with no underscores, in any case.
fn item_key(
	state: &ClientState,
	location: &str,
) -> Option<String> {
	let (module, name) = location.split_once(':')?;
	let wanted = name.replace('_', "").to_ascii_lowercase();
	let items = state.items.borrow();
	items
		.full_types()
		.into_iter()
		.find(|full| {
			full.split_once('.').is_some_and(|(have_module, kind)| {
				have_module.eq_ignore_ascii_case(module) && kind.to_ascii_lowercase() == wanted
			})
		})
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getItemKey", &[], "String", |c| {
			let location = location_of(c.state, c.this_raw()?);
			Ok(item_key(c.state, &location).map_or(Return::Null, Return::Text))
		})
		.method("getTranslationName", &[], "String", |c| {
			let location = location_of(c.state, c.this_raw()?);
			Ok(Return::Text(location.split_once(':').map_or(location.clone(), |(_, name)| name.to_owned())))
		})
		.method("toString", &[], "String", |c| Ok(Return::Text(location_of(c.state, c.this_raw()?))))
		.describe(|state, raw| location_of(state, raw))
		.build()
}
