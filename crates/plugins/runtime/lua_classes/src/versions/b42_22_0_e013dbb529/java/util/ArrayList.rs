//! The Lua class `java.util.ArrayList`.
//!
//! The lists of the host: the lists of definitions and of elements, the list of a container's items (`getItems`) and the lists the
//! item calls give back (`AddItems`, `RemoveAll`). All are lists of Lua values in the client state's store.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return, Value};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::{Host, fail};
use crate::support::params::INT;

pub const LONG_NAME: &str = "java.util.ArrayList";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "ArrayList", LONG_NAME)
		.constructor(&[], |c| Ok(c.host.client().lists.make("ArrayList", Vec::new())))
		.method("add", &[ParamType::Object], "boolean", |c| {
			let value = c.value_arg(0).unwrap_or(Value::Nil);
			value_list(c, |list| list.push(value))?;
			Ok(Return::Bool(true))
		})
		.method("size", &[], "int", |c| Ok(Return::Int(value_list(c, |list| list.len())? as i64)))
		.method("isEmpty", &[], "boolean", |c| {
			Ok(Return::Bool(value_list(c, |list| list.is_empty())?))
		})
		.method("get", &[INT], "Object", |c| {
			let at = usize::try_from(c.int(0)).map_err(|_| fail("index out of range"))?;
			value_list(c, |list| list.get(at).cloned())?
				.map(Return::Value)
				.ok_or_else(|| fail(format!("index {at} out of range")))
		})
		.build()
}

/// Runs `read` on the values of the list the call was made on.
fn value_list<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&mut Vec<Value>) -> R,
) -> Result<R, Exception> {
	c.host.client().lists.with(c.call(), read)
}
