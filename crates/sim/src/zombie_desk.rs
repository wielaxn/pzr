//! The zombies' view of the path service: they ask for routes through [`RouteDesk`] and the service answers after its measured delay.

use pz_core::Tick;
use pz_entities::Handle;
use pz_nav::{EdgePiece, PathAnswer, door_is_open_between};
use pz_world::{SquarePos, WorldView};
use pz_zombies::{RouteDesk, RouteTicket, piece_between};

use crate::paths::{PathService, PathTicket};

/// The path service as the zombies see it for the length of one phase.
pub(crate) struct ZombieDesk<'a> {
	pub(crate) service: &'a mut PathService,
	pub(crate) world: &'a dyn WorldView,
	pub(crate) now: Tick,
}

impl RouteDesk for ZombieDesk<'_> {
	fn ask(&mut self, who: Handle, from: SquarePos, to: SquarePos) -> Option<RouteTicket> {
		let ticket = self
			.service
			.request(self.world, self.now, who, from, to)
			.ok()?;
		Some(RouteTicket(ticket.number()))
	}

	fn take_answer(&mut self, ticket: RouteTicket) -> Option<PathAnswer> {
		self.service.take_answer(PathTicket::from_number(ticket.0))
	}

	fn edge_piece_between(&mut self, from: SquarePos, to: SquarePos) -> Option<EdgePiece> {
		let view = self.service.nav_view(self.world);
		piece_between(&view, from, to)
	}

	fn door_is_open(&self, from: SquarePos, to: SquarePos) -> bool {
		door_is_open_between(self.world, from, to)
	}
}
