//! The mailbox Rust code posts events to for Lua, and the list of handler errors the delivery steps report.

use crate::types::lua_event::LuaEvent;

/// Events waiting for Lua, in the order they were posted. Anything may post; the next delivery step hands them over.
#[derive(Debug, Default)]
pub struct LuaEvents {
	posted: Vec<LuaEvent>,
}

impl LuaEvents {
	/// Posts an event; it reaches the handlers at the next delivery step.
	pub fn post(
		&mut self,
		event: LuaEvent,
	) {
		self.posted.push(event);
	}

	/// Hands over every event posted so far, oldest first, and starts an empty mailbox.
	pub fn take(&mut self) -> Vec<LuaEvent> {
		std::mem::take(&mut self.posted)
	}

	/// How many events wait.
	pub fn len(&self) -> usize {
		self.posted.len()
	}

	/// Whether none wait.
	pub fn is_empty(&self) -> bool {
		self.posted.is_empty()
	}
}

/// Handlers that raised an error while an event ran, or events that found no Lua host; kept until the host reads them.
#[derive(Debug, Default)]
pub struct LuaEventErrors {
	errors: Vec<String>,
}

impl LuaEventErrors {
	/// Records one failure.
	pub fn record(
		&mut self,
		message: String,
	) {
		self.errors.push(message);
	}

	/// Hands over the failures so far and starts an empty list.
	pub fn take(&mut self) -> Vec<String> {
		std::mem::take(&mut self.errors)
	}

	/// The failures so far.
	pub fn as_slice(&self) -> &[String] {
		&self.errors
	}
}
