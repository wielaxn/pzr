//! Zombies stage: the routes asked for in this tick get their tickets, in the order they were asked.

use pz_entities::{In, Out, Res, ResMut, Time};

use crate::ecs::handoffs::{PathRequests, PathTickets};
use crate::ecs::resources::path_service::PathService;

/// Gives the path service the requests of this tick and hands the tickets back to the characters that asked. Nothing is searched yet.
pub fn accept_path_requests(
	requests: In<PathRequests>,
	time: Res<Time>,
	mut service: ResMut<PathService>,
	mut tickets: Out<PathTickets>,
) {
	for ask in &requests.0 {
		let ticket = service.accept(time.ticks(), ask.character, ask.actor, ask.start, ask.goal);
		tickets.0.push((ask.character, ticket));
	}
}
