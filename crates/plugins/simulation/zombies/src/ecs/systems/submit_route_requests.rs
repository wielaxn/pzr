//! Zombies stage: the routes the zombies want are handed to the path service, which gives their tickets and searches them as one batch.

use pz_entities::{In, Out};
use pz_nav::{Actor, PathAsk, PathRequests};

use crate::ecs::handoffs::{FollowOutcome, PlannedRequests, RouteRequest};

/// Hands on the requests in the order of the zombies' actions (the order of the entities), so that ticket numbers come out in that order.
pub fn submit_route_requests(
	planned: In<PlannedRequests>,
	followed: In<FollowOutcome>,
	mut asks: Out<PathRequests>,
) {
	let mut requests: Vec<&RouteRequest> = planned.0.iter().chain(&followed.requests).collect();
	requests.sort_by_key(|request| request.order);
	asks.0.extend(requests.into_iter().map(|request| PathAsk {
		character: request.zombie,
		actor: Actor::Zombie,
		start: request.from,
		goal: request.to,
	}));
}
