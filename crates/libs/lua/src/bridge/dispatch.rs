//! Running a call from Lua into an engine function: the self check, the argument count, the choice among
//! overloads, conversion, the call, and the failure rules (spec/lua-bridge/lua-java-bridge.md, C1 to C5, O1 to O5,
//! E1 to E5, V1 to V3).

use std::rc::{Rc, Weak};

use super::convert::Typing;
use super::def::{Arg, Call, ClassId, MethodDef, Overload, Return};
use crate::handle::{HandleBits, HandleStatus};
use crate::lua::{Inner, LogKind, Lua};
use crate::value::Value;
use crate::vm::{Native, Outcome, Raw};

/// Added to the text of every bridge error, as the original does (E1).
pub const ERROR_SUFFIX: &str = " java.lang.RuntimeException";

/// What sort of call a Lua function stands for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum CallKind {
	/// `obj:method(...)`; the first argument is the object.
	Instance,
	/// `Class.function(...)` or a global function.
	Static,
	/// `Class.new(...)`.
	Constructor,
}

/// The Lua function installed for one method, static function or constructor.
pub(crate) struct CallNative {
	pub lua: Weak<Inner>,
	pub kind: CallKind,
	/// The class whose table holds the function (instances must be of this class or below).
	pub class: Option<ClassId>,
	pub method: Rc<MethodDef>,
}

/// Why a call did not produce a result.
enum Failure {
	/// The call was rejected: a Lua error with this text (E1).
	Rejected(String),
	/// The engine function failed: no values, logged (E3); a constructor raises it (E4).
	Exception(String),
}

impl Native for CallNative {
	fn call(&self, raw: Raw<'_>) -> Outcome {
		let Some(inner) = self.lua.upgrade() else {
			raw.push_bytes(b"the Lua state is closed");
			return Outcome::Raise;
		};
		let lua = Lua::from_inner(inner);
		let _running = lua.inner.state.follow(raw);
		let args: Vec<Value> = (1..=raw.top()).map(|i| lua.read(i)).collect();
		match self.dispatch(&lua, &args) {
			Ok(result) => {
				drop(args);
				Outcome::Return(push_return(&lua, &result))
			}
			Err(Failure::Rejected(text)) => {
				raise_text(&lua, &self.method.name, LogKind::BridgeError, &text)
			}
			Err(Failure::Exception(text)) if self.kind == CallKind::Constructor => {
				raise_text(&lua, &self.method.name, LogKind::Exception, &text)
			}
			Err(Failure::Exception(text)) => {
				lua.log(LogKind::Exception, &text);
				Outcome::Return(0)
			}
		}
	}
}

fn raise_text(lua: &Lua, function_name: &str, kind: LogKind, text: &str) -> Outcome {
	lua.log(kind, text);
	lua.note_failing_native(function_name);
	lua.raw()
		.push_bytes(&crate::units::encode_text(&format!("{text}{ERROR_SUFFIX}")));
	Outcome::Raise
}

impl CallNative {
	fn dispatch(&self, lua: &Lua, args: &[Value]) -> Result<Return, Failure> {
		let (this, rest) = match self.kind {
			CallKind::Instance => {
				let this = self.check_self(lua, args)?;
				(Some(this), &args[1..])
			}
			_ => (None, args),
		};
		let (overload, converted) = self.choose(lua, args, rest)?;
		if has_null_for_primitive(overload, &converted) {
			return Err(Failure::Exception(
				"null given for a primitive parameter".to_string(),
			));
		}
		let mut call = Call {
			lua,
			this,
			args: converted,
		};
		(overload.run)(&mut call).map_err(|e| Failure::Exception(e.0))
	}

	/// C1: the first argument must be an object of the class that owns the method table, and live.
	fn check_self(&self, lua: &Lua, args: &[Value]) -> Result<HandleBits, Failure> {
		let owner = self.class.expect("instance methods belong to a class");
		let classes = lua.inner.classes.borrow();
		let object = match args.first() {
			Some(Value::Object(object)) if classes.is_subclass(object.class, owner) => object,
			_ => return Err(Failure::Rejected(self.function_call_help())),
		};
		let (bits, name) = (object.bits, classes.name(object.class).to_string());
		drop(classes);
		if bits.never_stale() {
			return Ok(bits);
		}
		match lua.resolver().status(bits) {
			HandleStatus::Live => Ok(bits),
			HandleStatus::Stale => Err(Failure::Rejected(format!(
				"{}: stale {name} handle, the object no longer exists",
				self.method.name
			))),
			HandleStatus::WrongKind => Err(Failure::Rejected(format!(
				"{}: the handle does not name a {name}",
				self.method.name
			))),
		}
	}

	/// The C1 message: how the method should have been called.
	fn function_call_help(&self) -> String {
		let first = &self.method.overloads[0];
		let params: Vec<String> = first
			.params
			.iter()
			.enumerate()
			.map(|(i, p)| {
				let name = p.name.clone().unwrap_or_else(|| format!("arg{}", i + 1));
				format!("{} {name}", p.ty.display())
			})
			.collect();
		format!(
			"{}: Expected a method call but got a function call. Correct syntax: {} obj:{}({})\n",
			self.method.name,
			first.returns,
			self.method.name,
			params.join(", ")
		)
	}

	/// Picks the signature (C4, C5, O1 to O4) and converts the arguments.
	fn choose<'m>(
		&'m self,
		lua: &Lua,
		all_args: &[Value],
		args: &[Value],
	) -> Result<(&'m Overload, Vec<Arg>), Failure> {
		let method = &*self.method;
		let classes = lua.inner.classes.borrow();
		let typing = Typing {
			lua,
			classes: &classes,
		};
		let single = method.overloads.len() == 1;
		let args = ignore_one_argument_of_parameterless(self.kind, method, args);
		if single {
			let overload = &method.overloads[0];
			if !overload.takes_any_arguments && overload.params.len() != args.len() {
				return Err(Failure::Rejected(argument_count_text(
					overload.params.len(),
					args.len(),
				)));
			}
			return convert_all(&typing, overload, args)
				.map(|converted| (overload, converted))
				.map_err(Failure::Rejected);
		}
		let mut candidates: Vec<&Overload> = method
			.overloads
			.iter()
			.filter(|o| o.takes_any_arguments || o.params.len() == args.len())
			.collect();
		candidates.sort_by_key(|o| o.is_all_int());
		for pass in [Pass::Exact, Pass::Primitive] {
			let hit = candidates.iter().find(|o| {
				o.params.iter().zip(args).all(|(p, a)| match pass {
					Pass::Exact => typing.matches_exactly(&p.ty, a),
					Pass::Primitive => typing.matches_primitive(&p.ty, a),
				})
			});
			if let Some(overload) = hit {
				let converted = convert_all(&typing, overload, args).map_err(Failure::Rejected)?;
				return Ok((overload, converted));
			}
		}
		// An overloaded name that fits nothing reports every argument, even when one signature had the right
		// number of parameters (the measured behaviour, rule O4; the spec text on this is under review).
		for overload in &candidates {
			if let Ok(converted) = convert_all(&typing, overload, args) {
				return Ok((overload, converted));
			}
		}
		Err(Failure::Rejected(no_implementation_text(
			&typing,
			&method.name,
			all_args,
		)))
	}
}

#[derive(Clone, Copy)]
enum Pass {
	Exact,
	Primitive,
}

/// C5: a static function or constructor without parameters ignores a single argument.
fn ignore_one_argument_of_parameterless<'a>(
	kind: CallKind,
	method: &MethodDef,
	args: &'a [Value],
) -> &'a [Value] {
	let parameterless = method.overloads.len() == 1
		&& method.overloads[0].params.is_empty()
		&& !method.overloads[0].takes_any_arguments;
	if kind != CallKind::Instance && parameterless && args.len() == 1 {
		&args[..0]
	} else {
		args
	}
}

fn convert_all(
	typing: &Typing<'_>,
	overload: &Overload,
	args: &[Value],
) -> Result<Vec<Arg>, String> {
	overload
		.params
		.iter()
		.zip(args)
		.map(|(p, a)| typing.convert(&p.ty, a))
		.collect()
}

/// V8: nil reaches a primitive parameter, and the call then fails inside the engine.
fn has_null_for_primitive(overload: &Overload, args: &[Arg]) -> bool {
	overload
		.params
		.iter()
		.zip(args)
		.any(|(p, a)| p.ty.is_primitive() && matches!(a, Arg::Null))
}

/// C4: "expected N argument(s), got M".
fn argument_count_text(expected: usize, got: usize) -> String {
	let noun = if expected == 1 {
		"argument"
	} else {
		"arguments"
	};
	format!("expected {expected} {noun}, got {got}")
}

/// O4: no signature fits; every argument is printed with its class (self first for instance calls).
fn no_implementation_text(typing: &Typing<'_>, name: &str, all_args: &[Value]) -> String {
	let printed: Vec<String> = all_args
		.iter()
		.map(|a| format!("class {} {}", typing.long_name(a), typing.value_text(a)))
		.collect();
	format!(
		"No implementation found for function: {name}({}))",
		printed.join(", ")
	)
}

/// Pushes the result values (V1 to V3) and returns how many were pushed.
fn push_return(lua: &Lua, result: &Return) -> i32 {
	let raw = lua.raw();
	match result {
		Return::Void => return 0,
		_ => push_one(lua, result),
	}
	debug_assert!(raw.top() >= 1);
	1
}

fn push_one(lua: &Lua, result: &Return) {
	let raw = lua.raw();
	match result {
		Return::Void | Return::Null => raw.push_nil(),
		Return::Bool(b) => raw.push_bool(*b),
		Return::Int(n) => raw.push_number(*n as f64),
		Return::Float(f) => raw.push_number(f64::from(*f)),
		Return::Double(d) => raw.push_number(*d),
		Return::Text(text) => raw.push_bytes(&crate::units::encode_text(text)),
		Return::Value(value) => lua.push(value),
		Return::Object { bits, class } => match lua.inner.classes.borrow().id_of(class) {
			Some(id) => super::install::push_object(lua, *bits, id),
			None => raw.push_nil(),
		},
		Return::Array(items) => {
			raw.new_table();
			for (i, item) in items.iter().enumerate() {
				push_one(lua, item);
				raw.raw_set_index(-2, i as i32 + 1);
			}
		}
	}
}
