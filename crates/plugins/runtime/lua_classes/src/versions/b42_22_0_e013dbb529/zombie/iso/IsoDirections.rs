//! The Lua class `zombie.iso.IsoDirections`: the eight compass directions. The constants are the surface list's; the members turn a direction by
//! eighths of a circle.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::compass::{COMPASS, place_of, turned as compass_turned};
use crate::support::client::enum_members::{member, this_name};
use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::INT;

pub const LONG_NAME: &str = "zombie.iso.IsoDirections";
pub const CLASS_NAME: &str = "IsoDirections";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("name", &[], "String", |c| Ok(Return::Text(this_name(c, CLASS_NAME)?)))
		.method("ordinal", &[], "int", |c| {
			Ok(Return::Int(place_of(&this_name(c, CLASS_NAME)?) as i64))
		})
		.method("RotLeft", &[], "IsoDirections", |c| turned(c, 1))
		.method("RotLeft", &[INT], "IsoDirections", |c| turned(c, c.int(0)))
		.method("RotRight", &[], "IsoDirections", |c| turned(c, -1))
		.method("RotRight", &[INT], "IsoDirections", |c| turned(c, -c.int(0)))
		.method("Rot180", &[], "IsoDirections", |c| turned(c, 4))
		.method("isCardinal", &[], "boolean", |c| {
			Ok(Return::Bool(place_of(&this_name(c, CLASS_NAME)?).is_multiple_of(2)))
		})
		.method("isDiagonal", &[], "boolean", |c| {
			Ok(Return::Bool(place_of(&this_name(c, CLASS_NAME)?) % 2 == 1))
		})
		.static_fn("fromIndex", &[INT], "IsoDirections", |c| {
			let name = usize::try_from(c.int(0)).ok().and_then(|at| COMPASS.get(at));
			Ok(name.map_or(Return::Null, |name| member(c.lua(), CLASS_NAME, name)))
		})
		.build()
}

/// The direction `steps` eighths of a circle to the left of the one the method was called on.
fn turned(
	c: &crate::support::client::state_class::Cx<'_, '_, ClientState>,
	steps: i64,
) -> Result<Return, pz_lua::Exception> {
	let name = this_name(c, CLASS_NAME)?;
	Ok(member(c.lua(), CLASS_NAME, compass_turned(&name, steps)))
}
