//! Route requests of a world's characters, between ticks (the same calls a phase makes through its context). The Nav phase hands the
//! answers back; see [`PathService`](crate::PathService).

use pz_entities::Handle;
use pz_nav::PathAnswer;
use pz_world::SquarePos;

use super::World;
use crate::error::SimError;
use crate::paths::{PathAnswered, PathTicket};

impl World {
	/// The character asks, now, for a route from the centre of the square `start` to the centre of `goal`. The answer is read from
	/// the world as it is at this moment and handed back three updates later when it is the only request (spec navigation N2, N15).
	pub fn request_path(
		&mut self,
		character: Handle,
		start: SquarePos,
		goal: SquarePos,
	) -> Result<PathTicket, SimError> {
		self.state.entities.resolve(character)?;
		let state = &mut self.state;
		state
			.paths
			.request(state.terrain.as_ref(), state.tick, character, start, goal)
	}

	/// The answer of a request, once it has been handed back and until it is taken.
	pub fn path_answer(&self, ticket: PathTicket) -> Option<&PathAnswer> {
		self.state.paths.answer(ticket)
	}

	/// Takes the answer of a request (the service forgets it).
	pub fn take_path_answer(&mut self, ticket: PathTicket) -> Option<PathAnswer> {
		self.state.paths.take_answer(ticket)
	}

	/// The requests answered since the last call, in the order they were handed back.
	pub fn take_path_events(&mut self) -> Vec<PathAnswered> {
		self.state.paths.take_answered()
	}

	/// How many route requests are waiting for their answer.
	pub fn paths_in_flight(&self) -> usize {
		self.state.paths.in_flight()
	}
}
