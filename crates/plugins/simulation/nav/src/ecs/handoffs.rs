//! The values the nav plugin's systems hand to each other and to the systems that ask for routes within one tick (ecs.md 17.2). Each is
//! made by one system and read by the systems after it; none survives the tick.

use pz_entities::Handoff;
use pz_entities::hecs::Entity;

use crate::types::path_ask::PathAsk;
use crate::types::path_ticket::PathTicket;

// pzr:dev D017 a path handoff has one producer, so a second asking plugin must hand its requests to the same system
/// The routes asked for in this tick, in the order the tickets are to be given. One system makes it (the plugin that asks for routes), and
/// `accept_path_requests` takes it.
#[derive(Debug, Default)]
pub struct PathRequests(pub Vec<PathAsk>);

impl Handoff for PathRequests {
	fn clear(&mut self) {
		self.0.clear();
	}
}

/// The ticket each asking character was given, in the order they asked.
#[derive(Debug, Default)]
pub struct PathTickets(pub Vec<(Entity, PathTicket)>);

impl Handoff for PathTickets {
	fn clear(&mut self) {
		self.0.clear();
	}
}
