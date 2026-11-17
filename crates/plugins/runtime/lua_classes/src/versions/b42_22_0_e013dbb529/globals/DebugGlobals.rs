//! The reflection helpers of debug mode (spec/ui/debug-mode.md DB81, DB95): `getNumClassFunctions`, `getClassFunction`, `getNumClassFields`,
//! `getClassField`, `getClassFieldVal`, `getMethodParameterCount`, `getMethodParameter` and `getClassSimpleName`. They list the members of OUR engine
//! objects, the methods the Lua can call, in place of the stock's Java members. Without debug mode each call raises an error that is logged and counted and
//! gives the Lua no value. Our objects expose no fields, so the field helpers list none.

use std::rc::Rc;

use pz_lua::{Exception, MethodDef, ParamType, Return, Value};

use crate::support::client::ClientState;
use crate::support::client::state_class::{Cx, StateClass, nothing, object};
use crate::support::host::Host;
use crate::support::params::{INT, class};

/// The class of the objects `getClassFunction` returns.
const METHOD_CLASS: &str = "Method";
const OBJECT: ParamType = ParamType::Object;

/// The text of the error a call raises without debug mode.
fn refusal(name: &str) -> String {
	format!("{name} is available in debug mode only")
}

/// Refuses the call outside debug mode: the error is kept in the list and raised, so the Lua gets no value.
fn require_debug(
	c: &Cx<'_, '_, ClientState>,
	name: &str,
) -> Result<(), Exception> {
	if c.state.debug.mode() {
		return Ok(());
	}
	let text = refusal(name);
	c.state.debug.record_error(text.clone());
	Err(Exception(text))
}

/// The methods of the class of argument 0, none when it is not an engine object.
fn methods_of(c: &Cx<'_, '_, ClientState>) -> Vec<pz_lua::MethodSummary> {
	match c.value(0) {
		Some(Value::Object(object)) => c.lua().class_methods_of(&object),
		_ => Vec::new(),
	}
}

// pzr:ext D1061 the helpers list the methods our objects offer to the Lua, not the Java members of the original's classes; our objects have no fields
pub fn functions(host: &Rc<Host>) -> Vec<MethodDef> {
	let methods_of_object =
		StateClass::<ClientState>::new(host.client(), "DebugGlobals", "DebugGlobals")
			.static_fn("getNumClassFunctions", &[OBJECT], "int", |c| {
				require_debug(c, "getNumClassFunctions")?;
				let methods = methods_of(c);
				Ok(if methods.is_empty() {
					Return::Void
				} else {
					Return::Int(methods.len() as i64)
				})
			})
			.static_fn("getClassFunction", &[OBJECT, INT], "Method", |c| {
				require_debug(c, "getClassFunction")?;
				let found =
					usize::try_from(c.int(1)).ok().and_then(|at| methods_of(c).get(at).cloned());
				Ok(found.map_or(Return::Void, |member| {
					object(METHOD_CLASS, c.state.debug.intern_member(member))
				}))
			})
			.static_fn("getNumClassFields", &[OBJECT], "int", |c| {
				require_debug(c, "getNumClassFields")?;
				Ok(if methods_of(c).is_empty() {
					Return::Void
				} else {
					Return::Int(0)
				})
			})
			.static_fn("getClassField", &[OBJECT, INT], "Field", |c| {
				require_debug(c, "getClassField")?;
				Ok(Return::Void)
			})
			.static_fn("getClassFieldVal", &[OBJECT, class("Field")], "Object", |c| {
				require_debug(c, "getClassFieldVal")?;
				Ok(Return::Void)
			})
			.static_fn("getMethodParameterCount", &[class(METHOD_CLASS)], "int", |c| {
				require_debug(c, "getMethodParameterCount")?;
				let member = c.object_raw(0).and_then(|place| c.state.debug.member(place as usize));
				Ok(member
					.map_or(Return::Void, |member| Return::Int(member.parameters.len() as i64)))
			})
			.static_fn("getMethodParameter", &[class(METHOD_CLASS), INT], "String", |c| {
				require_debug(c, "getMethodParameter")?;
				let member = c.object_raw(0).and_then(|place| c.state.debug.member(place as usize));
				let at = usize::try_from(c.int(1)).ok();
				let parameter =
					member.zip(at).and_then(|(member, at)| member.parameters.get(at).cloned());
				Ok(parameter.map_or(Return::Void, Return::Text))
			})
			.static_fn("getClassSimpleName", &[OBJECT], "String", |c| {
				require_debug(c, "getClassSimpleName")?;
				match c.value(0) {
					Some(Value::Object(object)) => Ok(Return::Text(c.lua().class_name_of(&object))),
					_ => nothing(),
				}
			});
	methods_of_object.build().statics
}
