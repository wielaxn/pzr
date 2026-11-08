//! The zombies' view of the path service for the length of one system: they take the answers that are due through [`RouteDesk`], after
//! the service's measured delay.

use pz_nav::{EdgePiece, PathAnswer, PathService, PathTicket, door_is_open_between};
use pz_world::{SquarePos, WorldView};

use crate::logic::route::{RouteDesk, RouteTicket, piece_between};

/// The path service as the zombies see it for the length of one system.
pub struct ZombieDesk<'a> {
	/// The service the answers are taken from.
	pub service: &'a mut PathService,
	/// The squares the finder and the crossing readers look at.
	pub world: &'a dyn WorldView,
}

impl RouteDesk for ZombieDesk<'_> {
	fn take_answer(
		&mut self,
		ticket: RouteTicket,
	) -> Option<PathAnswer> {
		self.service.take_answer(PathTicket::from_number(ticket.0))
	}

	fn edge_piece_between(
		&mut self,
		from: SquarePos,
		to: SquarePos,
	) -> Option<EdgePiece> {
		let view = self.service.nav_view(self.world);
		piece_between(&view, from, to)
	}

	fn door_is_open(
		&self,
		from: SquarePos,
		to: SquarePos,
	) -> bool {
		door_is_open_between(self.world, from, to)
	}
}
