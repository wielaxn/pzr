//! The path service: characters ask for a route from one square to another, and the answer is handed back a few updates later
//! (spec `spec/sim/navigation.md` N2 and N15; design `docs/design/nav.md`).
//!
//! - [`PathService::accept`] takes a request and gives its [`PathTicket`] at once; [`PathService::search_accepted`] then answers every
//!   request accepted since the last search as one batch, over the world as it is at that moment (an edit made after the search does
//!   not change an answer), and parks the answers in the [`AnswerQueue`], which says in which update each may be handed back. The
//!   systems of the nav plugin do the two steps one after the other in the stage of the requests; [`PathService::request`] does both
//!   for one request, for callers outside the scheduler.
//! - [`PathService::deliver_due`] is the Nav stage's work: it hands the answers that are due to their askers' side of the service,
//!   in the order they were asked, and drops those of characters that are gone.
//! - [`PathService::answer`] and [`PathService::take_answer`] read an answer by its [`PathTicket`]; [`PathService::take_answered`]
//!   lists the tickets answered since the last call, in delivery order.
//!
//! An update is one tick of the world. Nothing here is random: the same world, requests and ticks give the same answers.

use std::collections::BTreeMap;

use pz_entities::hecs::Entity;
use pz_world::{SquarePos, WorldView};

use crate::ecs::resources::search_workers::{SearchPolicy, SearchWorkers};
use crate::logic::{Actor, AnswerQueue, PathAnswer, PathRequest, Searcher, WorldNavView};
use crate::types::path_ticket::{PathAnswered, PathTicket};

/// A request that has its ticket and has not been searched yet.
struct Accepted {
	ticket: PathTicket,
	asked_at: u64,
	character: Entity,
	request: PathRequest,
}

/// A request in flight: who asked, and what the finder said.
struct InFlight {
	character: Entity,
	answer: PathAnswer,
}

/// Answers route requests after the measured delay.
pub struct PathService {
	searcher: Searcher,
	workers: SearchWorkers,
	accepted: Vec<Accepted>,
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
			searcher: Searcher::new(),
			workers: SearchWorkers::default(),
			accepted: Vec::new(),
			queue: AnswerQueue::new(),
			in_flight: BTreeMap::new(),
			answered: BTreeMap::new(),
			newly_answered: Vec::new(),
			next_ticket: 0,
		}
	}

	/// The character asks, in update `now`, for a route from the centre of the square `start` to the centre of `goal`; the request is
	/// searched with the next batch ([`search_accepted`](PathService::search_accepted)).
	///
	/// `actor` is the kind of character, which decides which rules apply: a zombie's or a player's. Tickets are numbered in the order
	/// requests are accepted.
	pub fn accept(
		&mut self,
		now: u64,
		character: Entity,
		actor: Actor,
		start: SquarePos,
		goal: SquarePos,
	) -> PathTicket {
		let accepted = self.number_request(now, character, actor, start, goal);
		let ticket = accepted.ticket;
		self.accepted.push(accepted);
		ticket
	}

	/// Answers every request accepted since the last search over `world` as it is now, and parks the answers in the queue in the order
	/// the requests were accepted. A big enough batch is spread over the workers of the [`SearchPolicy`]; the answers are the same
	/// whichever way it is searched.
	pub fn search_accepted(
		&mut self,
		world: &(dyn WorldView + Sync),
	) {
		let requests: Vec<PathRequest> =
			self.accepted.iter().map(|accepted| accepted.request).collect();
		let answers = self
			.workers
			.search(world, &requests)
			.unwrap_or_else(|| self.search_here(world, &requests));
		let accepted = std::mem::take(&mut self.accepted);
		for (accepted, answer) in accepted.into_iter().zip(answers) {
			self.park(accepted, answer);
		}
	}

	/// The character asks, in update `now`, and the request is searched at once, on the calling thread, over the world as it is at that
	/// moment. For callers outside the scheduler (tests, probes); the systems accept a tick's requests and search them as a batch.
	pub fn request(
		&mut self,
		world: &dyn WorldView,
		now: u64,
		character: Entity,
		actor: Actor,
		start: SquarePos,
		goal: SquarePos,
	) -> PathTicket {
		let accepted = self.number_request(now, character, actor, start, goal);
		let ticket = accepted.ticket;
		let answer = self.searcher.search(world, &accepted.request);
		self.park(accepted, answer);
		ticket
	}

	/// How batches are searched.
	pub fn search_policy(&self) -> SearchPolicy {
		self.workers.policy()
	}

	/// Chooses how batches are searched: how many workers, and from how many requests they are used.
	pub fn set_search_policy(
		&mut self,
		policy: SearchPolicy,
	) {
		self.workers.set_policy(policy);
	}

	/// The Nav stage of update `now`: answers that are due are handed back; those of characters that are gone (`is_alive` says
	/// no) are dropped.
	pub fn deliver_due(
		&mut self,
		now: u64,
		is_alive: impl Fn(Entity) -> bool,
	) {
		for ticket in self.queue.take_due(now) {
			let Some(request) = self.in_flight.remove(&ticket) else {
				continue;
			};
			if !is_alive(request.character) {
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
	pub fn answer(
		&self,
		ticket: PathTicket,
	) -> Option<&PathAnswer> {
		self.answered.get(&ticket)
	}

	/// Takes the answer of a ticket (it is forgotten by the service).
	pub fn take_answer(
		&mut self,
		ticket: PathTicket,
	) -> Option<PathAnswer> {
		self.answered.remove(&ticket)
	}

	/// The tickets answered since the last call, in the order they were handed back.
	pub fn take_answered(&mut self) -> Vec<PathAnswered> {
		std::mem::take(&mut self.newly_answered)
	}

	/// How many requests are waiting for their answer (accepted ones that are not searched yet included).
	pub fn in_flight(&self) -> usize {
		self.in_flight.len() + self.accepted.len()
	}

	/// The service's navigation view over a world, for reading the pieces on the edges of squares (what a zombie crosses on its route).
	pub fn nav_view<'w>(
		&'w mut self,
		world: &'w dyn WorldView,
	) -> WorldNavView<'w> {
		self.searcher.view(world)
	}

	/// Forgets what the service has worked out about the world (a different world is going to be read).
	pub fn forget_world(&mut self) {
		self.searcher.forget_world();
		self.workers.forget_world();
	}

	fn number_request(
		&mut self,
		now: u64,
		character: Entity,
		actor: Actor,
		start: SquarePos,
		goal: SquarePos,
	) -> Accepted {
		Accepted {
			ticket: self.next_ticket(),
			asked_at: now,
			character,
			request: PathRequest {
				actor,
				start,
				goal,
			},
		}
	}

	fn search_here(
		&mut self,
		world: &dyn WorldView,
		requests: &[PathRequest],
	) -> Vec<PathAnswer> {
		requests.iter().map(|request| self.searcher.search(world, request)).collect()
	}

	fn park(
		&mut self,
		accepted: Accepted,
		answer: PathAnswer,
	) {
		self.queue.submit(
			accepted.ticket,
			accepted.asked_at,
			answer.status(),
			accepted.request.actor,
		);
		self.in_flight.insert(
			accepted.ticket,
			InFlight {
				character: accepted.character,
				answer,
			},
		);
	}

	fn next_ticket(&mut self) -> PathTicket {
		let ticket = PathTicket::from_number(self.next_ticket);
		self.next_ticket += 1;
		ticket
	}
}
