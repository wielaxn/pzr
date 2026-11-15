//! The Lua class `java.util.HashSet`: a set of Lua values, which an engine call hands to Lua (a text option's `getSplitCSVList`) and Lua makes with
//! `HashSet.new()` (spec/sim/live-start.md LS36). A value is in the set once; two values are the same when Lua finds them equal.

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "java.util.HashSet";
pub const CLASS_NAME: &str = "HashSet";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// Whether the set holds the value given as argument 0.
fn holds(c: &Cx<'_, '_, ClientState>) -> Result<bool, pz_lua::Exception> {
	let wanted = c.value(0).unwrap_or(pz_lua::Value::Nil);
	c.state.lists.with(c.call(), |set| set.iter().any(|value| c.lua().raw_equal(value, &wanted)))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.constructor(&[], |c| Ok(c.state.lists.make(CLASS_NAME, Vec::new())))
		.method("size", &[], "int", |c| {
			Ok(Return::Int(c.state.lists.with(c.call(), |set| set.len())? as i64))
		})
		.method("isEmpty", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.lists.with(c.call(), |set| set.is_empty())?))
		})
		.method("contains", &[ParamType::Object], "boolean", |c| Ok(Return::Bool(holds(c)?)))
		.method("add", &[ParamType::Object], "boolean", |c| {
			if holds(c)? {
				return Ok(Return::Bool(false));
			}
			let value = c.value(0).unwrap_or(pz_lua::Value::Nil);
			c.state.lists.with(c.call(), |set| set.push(value))?;
			Ok(Return::Bool(true))
		})
		.method("remove", &[ParamType::Object], "boolean", |c| {
			let wanted = c.value(0).unwrap_or(pz_lua::Value::Nil);
			let removed = c.state.lists.with(c.call(), |set| {
				let at = set.iter().position(|value| c.lua().raw_equal(value, &wanted));
				at.map(|at| set.remove(at)).is_some()
			})?;
			Ok(Return::Bool(removed))
		})
		.method("clear", &[], "void", |c| {
			c.state.lists.with(c.call(), |set| set.clear())?;
			Ok(Return::Void)
		})
		.build()
}
