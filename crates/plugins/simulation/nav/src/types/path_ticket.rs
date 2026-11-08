//! The name of one route request.

use pz_entities::hecs::Entity;

/// The name of one route request, given back by `PathService::request` and kept until the answer is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PathTicket(u64);

impl PathTicket {
	/// The ticket as a plain number, for logs and for callers that keep it in their own types.
	pub fn number(self) -> u64 {
		self.0
	}

	/// The ticket with this number, as [`number`](PathTicket::number) gave it.
	pub fn from_number(number: u64) -> PathTicket {
		PathTicket(number)
	}
}

/// A ticket whose answer has just been handed back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathAnswered {
	/// The ticket the request was given.
	pub ticket: PathTicket,
	/// The character that asked.
	pub character: Entity,
}
