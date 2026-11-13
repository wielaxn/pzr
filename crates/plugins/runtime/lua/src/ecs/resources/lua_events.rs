//! The mailbox Rust code posts events to for Lua, and the list of handler errors the delivery steps report.

use crate::ecs::lua_thread::DeliveryFailure;
use crate::logic::host::EventError;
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

	/// Records what firing the event `name` did: each handler that raised an error, an event that found no Lua host, an error of the VM itself.
	pub fn record_firing(
		&mut self,
		name: &str,
		result: Result<Vec<EventError>, DeliveryFailure>,
	) {
		match result {
			Ok(failed) => {
				for error in failed {
					self.record(format!(
						"{}: {} [{}]",
						error.event,
						error.message,
						error
							.stack
							.lines()
							.filter(
								|line| !line.trim().is_empty() && !line.contains("stack traceback")
							)
							.take(3)
							.collect::<Vec<_>>()
							.join(" | ")
					));
				}
			}
			// pzr:dev D020 an event with no Lua host is dropped and recorded, and a failing handler does not stop the others
			Err(DeliveryFailure::NoHost) => {
				self.record(format!("{name}: no Lua host on this thread"))
			}
			Err(DeliveryFailure::Vm(message)) => self.record(format!("{name}: {message}")),
		}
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
