//! A Rust event on its way to Lua: the event's name and the plain values its handlers receive.

use std::borrow::Cow;

/// One argument of an event: the plain values Lua handlers can be handed without an object table.
#[derive(Debug, Clone, PartialEq)]
pub enum EventArgument {
	Nil,
	Bool(bool),
	Number(f64),
	Text(String),
}

/// An event for the handlers of `Events.<name>`.
#[derive(Debug, Clone, PartialEq)]
pub struct LuaEvent {
	/// The event's name, as `Events` has it (`OnTick`, `OnNewGame`).
	pub name: Cow<'static, str>,
	/// What the handlers are called with, in order.
	pub arguments: Vec<EventArgument>,
}

impl LuaEvent {
	/// An event with no arguments.
	pub fn named(name: impl Into<Cow<'static, str>>) -> LuaEvent {
		LuaEvent {
			name: name.into(),
			arguments: Vec::new(),
		}
	}

	/// The same event with one more argument.
	pub fn with(
		mut self,
		argument: EventArgument,
	) -> LuaEvent {
		self.arguments.push(argument);
		self
	}
}
