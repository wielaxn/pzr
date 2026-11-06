//! The path service: characters ask for a route from one square to another, and the answer is handed back a few updates later
//! (spec `spec/sim/navigation.md` N2 and N15; design `docs/design/nav.md`).
//!
//! - [`PathService::request`] asks the path finder at once, over the world as it is at that moment (the finder reads the squares
//!   when the route is asked for: spec "Inputs"; an edit made after the request does not change its answer), and parks the
//!   answer in the [`AnswerQueue`], which says in which update it may be handed back: three updates after a lone request, the
//!   first eight of a burst at the third update and four more at each update after.
//! - [`PathService::deliver_due`] is the Nav phase's work. It hands the answers that are due to their askers' side of the
//!   service, in the order they were asked, and drops those of characters that are gone.
//! - [`PathService::answer`] and [`PathService::take_answer`] read an answer by its [`PathTicket`]; [`PathService::take_answered`]
//!   lists the tickets answered since the last call, in delivery order, for the code that reacts to answers.
//!
//! An update is one tick of the world. Nothing here is random: the same world, requests and ticks give the same answers.

use std::collections::BTreeMap;

use pz_core::Tick;
use pz_entities::{Entities, EntityKind, Handle};
use pz_nav::{
	Actor, AnswerQueue, NavCache, PathAnswer, PathFinder, PathRequest, PathStatus, Route,
};
use pz_world::{SquarePos, WorldView};

use crate::error::SimError;

/// The name of one route request, given back by [`PathService::request`] and kept until the answer is taken.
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
	pub character: Handle,
}

/// A request in flight: who asked, and what the finder said when it was asked.
struct InFlight {
	character: Handle,
	answer: PathAnswer,
}

/// Answers route requests after the measured delay.
pub struct PathService {
	finder: PathFinder,
	cache: NavCache,
	queue: AnswerQueue<PathTicket>,
	in_flight: BTreeMap<PathTicket, InFlight>,
	answered: BTreeMap<PathTicket, PathAnswer>,
	newly_answered: Vec<PathAnswered>,
	next_ticket: u64,
}

impl Default for PathService {
	fn default() -> PathService {
		PathService::new()
	}
}

impl PathService {
	/// A service with nothing asked.
	pub fn new() -> PathService {
		PathService {
			finder: PathFinder::default(),
			cache: NavCache::new(),
			queue: AnswerQueue::new(),
			in_flight: BTreeMap::new(),
			answered: BTreeMap::new(),
			newly_answered: Vec::new(),
			next_ticket: 0,
		}
	}

	/// The character asks, in update `now`, for a route from the centre of the square `start` to the centre of `goal`.
	///
	/// The kind of the character decides which rules apply: a zombie's or a player's. Other kinds are not measured yet.
	pub fn request(
		&mut self,
		world: &dyn WorldView,
		now: Tick,
		character: Handle,
		start: SquarePos,
		goal: SquarePos,
	) -> Result<PathTicket, SimError> {
		let actor = actor_of(character.kind())?;
		let request = PathRequest { actor, start, goal };
		let mut route = Route::default();
		let status = self
			.finder
			.find_into(&self.cache.view(world), &request, &mut route);
		let ticket = self.next_ticket();
		self.queue.submit(ticket, now.0, status, actor);
		self.in_flight.insert(
			ticket,
			InFlight {
				character,
				answer: answer_of(status, route),
			},
		);
		Ok(ticket)
	}

	/// The Nav phase of update `now`: answers that are due are handed back (those of characters that are gone are dropped).
	pub fn deliver_due(&mut self, now: Tick, entities: &Entities) {
		for ticket in self.queue.take_due(now.0) {
			let Some(request) = self.in_flight.remove(&ticket) else {
				continue;
			};
			if !entities.is_alive(request.character) {
				continue;
			}
			self.answered.insert(ticket, request.answer);
			self.newly_answered.push(PathAnswered {
				ticket,
				character: request.character,
			});
		}
	}

	/// The answer of a ticket, once it has been handed back and until it is taken.
	pub fn answer(&self, ticket: PathTicket) -> Option<&PathAnswer> {
		self.answered.get(&ticket)
	}

	/// Takes the answer of a ticket (it is forgotten by the service).
	pub fn take_answer(&mut self, ticket: PathTicket) -> Option<PathAnswer> {
		self.answered.remove(&ticket)
	}

	/// The tickets answered since the last call, in the order they were handed back.
	pub fn take_answered(&mut self) -> Vec<PathAnswered> {
		std::mem::take(&mut self.newly_answered)
	}

	/// How many requests are waiting for their answer.
	pub fn in_flight(&self) -> usize {
		self.in_flight.len()
	}

	/// The service's navigation view over a world, for reading the pieces on the edges of squares (what a zombie crosses on its route).
	pub fn nav_view<'w>(&'w mut self, world: &'w dyn WorldView) -> pz_nav::WorldNavView<'w> {
		self.cache.view(world)
	}

	/// Forgets what the service has worked out about the world (a different world is going to be read).
	pub fn forget_world(&mut self) {
		self.cache.clear();
	}

	fn next_ticket(&mut self) -> PathTicket {
		let ticket = PathTicket(self.next_ticket);
		self.next_ticket += 1;
		ticket
	}
}

/// Which rules a character of this kind is routed by.
fn actor_of(kind: EntityKind) -> Result<Actor, SimError> {
	match kind {
		EntityKind::Player => Ok(Actor::Player),
		EntityKind::Zombie => Ok(Actor::Zombie),
		other => Err(SimError::NoRouteRules(other)),
	}
}

fn answer_of(status: PathStatus, route: Route) -> PathAnswer {
	match status {
		PathStatus::Found => PathAnswer::Found(route),
		PathStatus::Failed => PathAnswer::Failed,
		PathStatus::Arrived => PathAnswer::Arrived,
	}
}
