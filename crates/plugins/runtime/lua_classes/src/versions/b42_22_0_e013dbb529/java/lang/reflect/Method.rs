//! The Lua class `java.lang.reflect.Method`: one signature of an engine object's class, as `getClassFunction` of debug mode returns it (spec/ui/debug-mode.md
//! DB13, DB81, DB95). The raw name of an object is its place in the client's list of listed members. It prints as `public <return> <Class>.<name>(<parameters>)`.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::client::state_class::StateClass;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "java.lang.reflect.Method";
const CLASS_NAME: &str = "Method";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getName", &[], "String", |c| {
			let place = c.this_raw()? as usize;
			Ok(c.state.debug.member(place).map_or(Return::Null, |member| Return::Text(member.name)))
		})
		.method("getSimpleName", &[], "String", |c| {
			let place = c.this_raw()? as usize;
			Ok(c.state.debug.member(place).map_or(Return::Null, |member| Return::Text(member.name)))
		})
		.describe(|state, place| {
			state.debug.member(place as usize).map_or_else(
				|| LONG_NAME.to_owned(),
				|member| {
					format!(
						"public {} {}.{}({})",
						member.returns,
						member.class,
						member.name,
						member.parameters.join(", ")
					)
				},
			)
		})
		.build()
}
