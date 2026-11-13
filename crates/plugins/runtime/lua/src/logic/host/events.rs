//! The event registry: `Events.<name>.Add(f)` and `.Remove(f)` keep handlers, `triggerEvent` and the start sequence
//! run them (spec boot-values B8). The registry itself is a Lua script; this file wires it to the VM.

use std::cell::RefCell;
use std::rc::Rc;

use pz_lua::{
	Arg, Call, ClassDef, Exception, Function, Lua, LuaError, MethodDef, Overload, ParamType,
	Return, Value, engine_script,
};

const REGISTRY_SCRIPT: &str = engine_script(include_str!("../../../lua/event_registry.lua"));
/// `triggerEvent` takes the event name and up to this many arguments.
const TRIGGER_EXTRA_ARGUMENTS: usize = 8;
/// The global `triggerEvent` takes at most this many arguments after the name (spec/ui/events.md E9); the class function takes 8.
const GLOBAL_TRIGGER_EXTRA_ARGUMENTS: usize = 4;

/// One handler that raised an error while an event ran.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventError {
	pub event: String,
	pub message: String,
	/// The Lua stack at the failing call.
	pub stack: String,
}

/// The handlers of every event of one VM.
#[derive(Clone)]
pub struct EventRegistry {
	add_event: Function,
	trigger: Function,
	/// The names of the events fired so far, in order (by the engine and by the Lua's `triggerEvent`).
	fired: Rc<RefCell<Vec<String>>>,
	/// The lines the registry wrote to the client's log: a firing of a name no event has (E3) and the errors listeners raised in a firing from Lua (E7).
	log: Rc<RefCell<Vec<String>>>,
}

impl EventRegistry {
	/// Whether both are the registry of one VM.
	pub fn is_same_as(
		&self,
		other: &EventRegistry,
	) -> bool {
		Rc::ptr_eq(&self.fired, &other.fired)
	}
}

impl std::fmt::Debug for EventRegistry {
	fn fmt(
		&self,
		f: &mut std::fmt::Formatter<'_>,
	) -> std::fmt::Result {
		f.write_str("EventRegistry")
	}
}

impl EventRegistry {
	/// Gives every event table of the global `Events` working `Add` and `Remove` functions.
	pub(super) fn install(lua: &Lua) -> Result<EventRegistry, LuaError> {
		let mut script = lua.eval(REGISTRY_SCRIPT, "=event-registry")?.into_iter();
		let (Some(Value::Function(add_event)), Some(Value::Function(trigger))) =
			(script.next(), script.next())
		else {
			return Err(LuaError::host("the event registry script did not compile"));
		};
		Ok(EventRegistry {
			add_event,
			trigger,
			fired: Rc::default(),
			log: Rc::default(),
		})
	}

	/// The names of the events fired so far, in the order their listeners finished.
	pub fn fired_events(&self) -> Vec<String> {
		self.fired.borrow().clone()
	}

	/// The lines the registry wrote to the log so far.
	pub fn log_lines(&self) -> Vec<String> {
		self.log.borrow().clone()
	}

	/// Makes the event if it does not exist.
	pub fn add_event(
		&self,
		name: &str,
	) -> Result<(), LuaError> {
		self.add_event.call(&[Value::text(name)]).map(|_| ())
	}

	/// Runs the handlers of `name` with `args`, in the order they were added. A handler that raises an error does
	/// not stop the others; the errors come back.
	pub fn trigger(
		&self,
		name: &str,
		args: &[Value],
	) -> Result<Vec<EventError>, LuaError> {
		let mut all = vec![Value::text(name)];
		all.extend_from_slice(args);
		let ran = self.trigger.call(&all)?;
		// An event is noted when its listeners have returned, so an event fired inside a listener comes before the event that was running.
		self.fired.borrow_mut().push(name.to_string());
		if ran.get(1).and_then(Value::as_bool) == Some(true) {
			self.log.borrow_mut().push(format!("LuaEventManager: adding unknown event \"{name}\""));
		}
		let Some(Value::Table(errors)) = ran.into_iter().next() else {
			return Ok(Vec::new());
		};
		let mut found = Vec::new();
		for position in 1.. {
			let Value::Table(pair) = errors.get(&Value::Number(f64::from(position)))? else {
				break;
			};
			let text = |index: f64| {
				pair.get(&Value::Number(index)).map(|v| v.as_text().unwrap_or_default())
			};
			found.push(EventError {
				event: text(1.0)?,
				message: text(2.0)?,
				stack: text(3.0)?,
			});
		}
		Ok(found)
	}
}

/// The registry as the hand-written classes and the global functions share it: empty until the events are installed.
pub(super) type SharedRegistry = Rc<RefCell<Option<EventRegistry>>>;

fn registry_of(shared: &SharedRegistry) -> Result<EventRegistry, Exception> {
	shared.borrow().clone().ok_or_else(|| Exception("the events are not installed".to_string()))
}

fn trigger_from_lua(
	shared: &SharedRegistry,
	call: &Call<'_>,
) -> Result<Return, Exception> {
	let registry = registry_of(shared)?;
	let name = call.text(0).unwrap_or_default().to_string();
	let args: Vec<Value> = call
		.args
		.iter()
		.skip(1)
		.map(|arg| match arg {
			Arg::Value(value) => value.clone(),
			Arg::Text(text) => Value::text(text),
			Arg::Bool(flag) => Value::Bool(*flag),
			Arg::Int(n) => Value::Number(*n as f64),
			Arg::Float(n) => Value::Number(*n),
			_ => Value::Nil,
		})
		.collect();
	let errors =
		registry.trigger(&name, &args).map_err(|error| Exception(error.message().to_string()))?;
	// a listener that failed is logged and the firing returns as usual (E7)
	for error in errors {
		registry
			.log
			.borrow_mut()
			.push(format!("ERROR: Lua event {}> {}{}", error.event, error.message, error.stack));
	}
	Ok(Return::Void)
}

fn trigger_method(
	shared: &SharedRegistry,
	name: &str,
	most_arguments: usize,
) -> MethodDef {
	let overloads = (0..=most_arguments)
		.map(|extra| {
			let mut params = vec![ParamType::Text];
			params.extend(std::iter::repeat_n(ParamType::Object, extra));
			let shared = shared.clone();
			Overload::new(&params, "void", move |call| trigger_from_lua(&shared, call))
		})
		.collect();
	MethodDef {
		name: name.to_string(),
		overloads,
	}
}

/// `LuaEventManager.AddEvent(name)` and `LuaEventManager.triggerEvent(name, ...)`.
pub(super) fn event_manager_class(shared: &SharedRegistry) -> ClassDef {
	let mut class = ClassDef::new("LuaEventManager", "LuaEventManager");
	let add = shared.clone();
	class.statics.push(MethodDef::single(
		"AddEvent",
		Overload::new(&[ParamType::Text], "void", move |call| {
			registry_of(&add)?
				.add_event(call.text(0).unwrap_or_default())
				.map_err(|error| Exception(error.message().to_string()))?;
			Ok(Return::Void)
		}),
	));
	for name in ["triggerEvent", "triggerEventUnique", "triggerEventGarbage"] {
		class.statics.push(trigger_method(shared, name, TRIGGER_EXTRA_ARGUMENTS));
	}
	class
}

/// The global `triggerEvent(name, ...)`.
pub(super) fn trigger_global(shared: &SharedRegistry) -> MethodDef {
	trigger_method(shared, "triggerEvent", GLOBAL_TRIGGER_EXTRA_ARGUMENTS)
}
