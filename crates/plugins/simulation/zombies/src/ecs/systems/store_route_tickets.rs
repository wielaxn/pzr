//! Zombies stage: a zombie that asked for a route keeps the name of its request until the answer comes.

use pz_entities::{In, Query};
use pz_nav::PathTickets;

use crate::logic::mind::Mind;
use crate::logic::route::RouteTicket;

/// Writes each ticket into the pending request of the zombie that asked.
pub fn store_route_tickets(
	tickets: In<PathTickets>,
	mut minds: Query<&mut Mind>,
) {
	let mut view = minds.view();
	for (entity, ticket) in &tickets.0 {
		let Some(pending) = view.get_mut(*entity).and_then(|mind| mind.pending.as_mut()) else {
			continue;
		};
		pending.ticket = Some(RouteTicket(ticket.number()));
	}
}
