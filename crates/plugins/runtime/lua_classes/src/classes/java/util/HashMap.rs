//! The Lua class `java.util.HashMap`: the maps the engine hands to Lua (the experience boosts of a definition). Each is a list of pairs in the
//! order it was made; the methods are the readers the Lua uses (`size`, `isEmpty`, `get`, `containsKey`).

use std::rc::Rc;

use pz_lua::{ClassDef, Return, Value};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use pz_lua::ParamType;

pub const LONG_NAME: &str = "java.util.HashMap";
pub const CLASS_NAME: &str = "HashMap";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The value stored for the key given as argument 0, if any.
fn lookup(c: &Cx<'_, '_, ClientState>) -> Result<Option<Value>, pz_lua::Exception> {
	let key = c.value(0).unwrap_or(Value::Nil);
	c.state.maps.with(c.call(), |pairs| {
		pairs
			.iter()
			.find(|(stored, _)| c.lua().raw_equal(stored, &key))
			.map(|(_, value)| value.clone())
	})
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.constructor(&[], |c| Ok(c.state.maps.make(CLASS_NAME, Vec::new())))
		.method("size", &[], "int", |c| {
			Ok(Return::Int(c.state.maps.with(c.call(), |pairs| pairs.len())? as i64))
		})
		.method("isEmpty", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.maps.with(c.call(), |pairs| pairs.is_empty())?))
		})
		.method("get", &[ParamType::Object], "Object", |c| {
			Ok(lookup(c)?.map_or(Return::Null, Return::Value))
		})
		.method("containsKey", &[ParamType::Object], "boolean", |c| {
			Ok(Return::Bool(lookup(c)?.is_some()))
		})
		.method("put", &[ParamType::Object, ParamType::Object], "Object", |c| {
			let key = c.value(0).unwrap_or(Value::Nil);
			let value = c.value(1).unwrap_or(Value::Nil);
			let previous = c.state.maps.with(c.call(), |pairs| {
				match pairs.iter_mut().find(|(stored, _)| c.lua().raw_equal(stored, &key)) {
					Some((_, stored)) => Some(std::mem::replace(stored, value)),
					None => {
						pairs.push((key, value));
						None
					}
				}
			})?;
			Ok(previous.map_or(Return::Null, Return::Value))
		})
		.build()
}
