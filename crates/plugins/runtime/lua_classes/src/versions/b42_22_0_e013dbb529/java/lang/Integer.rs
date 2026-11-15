//! The Lua class `java.lang.Integer`: a whole number the engine hands to Lua as an object (the levels of a definition's experience boosts).
//! The object names its value in its raw name, so one number is always one object.

use std::rc::Rc;

use pz_lua::{ClassDef, HOST_OBJECT_KIND, HandleBits, Lua, LuaError, Return, Value};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "java.lang.Integer";
pub const CLASS_NAME: &str = "Integer";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The object for a number.
pub fn integer_value(
	lua: &Lua,
	number: i32,
) -> Result<Value, LuaError> {
	let bits = HandleBits {
		raw: i64::from(number) as u64,
		kind: HOST_OBJECT_KIND,
	};
	lua.make_object(bits, CLASS_NAME)
}

fn number_of(c: &Cx<'_, '_, ClientState>) -> Result<i64, pz_lua::Exception> {
	Ok(c.this_raw()? as i64)
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let mut class = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("intValue", &[], "int", |c| Ok(Return::Int(number_of(c)?)))
		.method("longValue", &[], "long", |c| Ok(Return::Int(number_of(c)?)))
		.method("doubleValue", &[], "double", |c| Ok(Return::Double(number_of(c)? as f64)))
		.method("floatValue", &[], "float", |c| Ok(Return::Float(number_of(c)? as f32)))
		.method("toString", &[], "String", |c| Ok(Return::Text(number_of(c)?.to_string())))
		.build();
	class.describe = Some(Rc::new(|bits| (bits.raw as i64).to_string()));
	class
}
