//! The Lua class `java.util.Stack`: a last-in first-out list of Lua values (spec/sim/live-start.md LS36).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return, Value};

use crate::support::client::state_class::{Cx, StateClass};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "java.util.Stack";
pub const CLASS_NAME: &str = "Stack";
const EMPTY_STACK: &str = "java.util.EmptyStackException";
const OUT_OF_RANGE: &str = "java.lang.ArrayIndexOutOfBoundsException: Array index out of range";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

fn top_or_empty(
	c: &Cx<'_, '_, ClientState>,
	remove: bool,
) -> Result<Return, Exception> {
	let top = c.state.lists.with(c.call(), |stack| {
		if remove {
			stack.pop()
		} else {
			stack.last().cloned()
		}
	})?;
	top.map(Return::Value).ok_or_else(|| Exception(EMPTY_STACK.to_owned()))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.constructor(&[], |c| Ok(c.state.lists.make(CLASS_NAME, Vec::new())))
		.method("size", &[], "int", |c| {
			Ok(Return::Int(c.state.lists.with(c.call(), |stack| stack.len())? as i64))
		})
		.method("isEmpty", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.lists.with(c.call(), |stack| stack.is_empty())?))
		})
		.method("contains", &[ParamType::Object], "boolean", |c| {
			let wanted = c.value(0).unwrap_or(Value::Nil);
			let found = c
				.state
				.lists
				.with(c.call(), |stack| stack.iter().any(|v| c.lua().raw_equal(v, &wanted)))?;
			Ok(Return::Bool(found))
		})
		.method("push", &[ParamType::Object], "Object", |c| {
			let value = c.value(0).unwrap_or(Value::Nil);
			c.state.lists.with(c.call(), |stack| stack.push(value.clone()))?;
			Ok(Return::Value(value))
		})
		.method("pop", &[], "Object", |c| top_or_empty(c, true))
		.method("peek", &[], "Object", |c| top_or_empty(c, false))
		.method("get", &[ParamType::Int], "Object", |c| {
			let index = usize::try_from(c.int(0)).ok();
			let held = c
				.state
				.lists
				.with(c.call(), |stack| index.and_then(|at| stack.get(at).cloned()))?;
			held.map(Return::Value)
				.ok_or_else(|| Exception(format!("{OUT_OF_RANGE}: {}", c.int(0))))
		})
		.method("clear", &[], "void", |c| {
			c.state.lists.with(c.call(), |stack| stack.clear())?;
			Ok(Return::Void)
		})
		.build()
}
