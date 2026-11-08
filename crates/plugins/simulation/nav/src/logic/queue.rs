//! When a route request is answered (spec N2 and N15): the delay is the simulation's to apply, so it lives apart from the search.
//!
//! The path finder runs on its own thread in the original and answers a few updates later. A single request is answered
//! three updates after it was asked (a found route) or two (a failure of a zombie's request); the player's failure takes
//! three. With many requests at once the first eight are answered at the third update and four more at each update after.
//! Measured: 1 and 5 requests 3 updates, 10 requests 4, 20 requests 6, 40 requests 11, and 80 requests 22 (this queue gives
//! 21 for the last: the "first 8 or so" is not exact for large bursts; spec N15).

use crate::logic::request::PathStatus;
use crate::logic::view::Actor;

/// Updates between a request and the answer of a found route, a lone request (spec N2).
pub const FOUND_DELAY_UPDATES: u64 = 3;
/// Updates until a zombie's failed request is answered (spec N15).
pub const ZOMBIE_FAILED_DELAY_UPDATES: u64 = 2;
/// Updates until a player's failed request is answered (spec N15).
pub const PLAYER_FAILED_DELAY_UPDATES: u64 = 3;
/// Updates until "arrived" is answered (spec N1).
pub const ARRIVED_DELAY_UPDATES: u64 = 2;
/// Answers delivered at the first update after an idle queue (spec N15: the first 8 or so).
pub const FIRST_BATCH_ANSWERS: usize = 8;
/// Answers delivered at each update after the first (spec N15).
pub const ANSWERS_PER_UPDATE: usize = 4;

/// The delay of a lone request with the given outcome.
pub fn lone_request_delay(
	status: PathStatus,
	actor: Actor,
) -> u64 {
	match (status, actor) {
		(PathStatus::Found, _) => FOUND_DELAY_UPDATES,
		(PathStatus::Arrived, _) => ARRIVED_DELAY_UPDATES,
		(PathStatus::Failed, Actor::Zombie) => ZOMBIE_FAILED_DELAY_UPDATES,
		(PathStatus::Failed, Actor::Player) => PLAYER_FAILED_DELAY_UPDATES,
	}
}

/// A request waiting for its answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Waiting<T> {
	token: T,
	answer_update: u64,
}

/// The queue of requests in flight: it says at which update each answer may be handed back.
///
/// The simulation asks the finder when a request is made (the result is the same whenever it is asked), puts the token and the
/// outcome here with [`AnswerQueue::submit`], and collects the tokens whose answer is due with [`AnswerQueue::take_due`] once
/// per update.
#[derive(Debug, Clone)]
pub struct AnswerQueue<T> {
	waiting: Vec<Waiting<T>>,
	/// The update at which the current burst gets the larger first batch, and how many answers that update has used.
	burst_update: u64,
	delivered_per_update: Vec<(u64, usize)>,
}

impl<T> Default for AnswerQueue<T> {
	fn default() -> AnswerQueue<T> {
		AnswerQueue {
			waiting: Vec::new(),
			burst_update: 0,
			delivered_per_update: Vec::new(),
		}
	}
}

impl<T: Copy> AnswerQueue<T> {
	/// A queue with nothing in flight.
	pub fn new() -> AnswerQueue<T> {
		AnswerQueue::default()
	}

	/// Puts a request into the queue at `update`; returns the update at which its answer is due.
	pub fn submit(
		&mut self,
		token: T,
		update: u64,
		status: PathStatus,
		actor: Actor,
	) -> u64 {
		if self.waiting.is_empty() {
			self.burst_update = update + lone_request_delay(status, actor);
			self.delivered_per_update.clear();
		}
		let earliest = update + lone_request_delay(status, actor);
		let answer_update = self.first_update_with_room(earliest);
		self.reserve_slot(answer_update);
		self.waiting.push(Waiting {
			token,
			answer_update,
		});
		answer_update
	}

	/// The tokens whose answer is due at `update` (or was due earlier and not taken), in the order they were submitted.
	pub fn take_due(
		&mut self,
		update: u64,
	) -> Vec<T> {
		let mut due = Vec::new();
		self.waiting.retain(|request| {
			let is_due = request.answer_update <= update;
			if is_due {
				due.push(request.token);
			}
			!is_due
		});
		due
	}

	/// How many requests are in flight.
	pub fn in_flight(&self) -> usize {
		self.waiting.len()
	}

	fn capacity_at(
		&self,
		update: u64,
	) -> usize {
		if update == self.burst_update {
			FIRST_BATCH_ANSWERS
		} else {
			ANSWERS_PER_UPDATE
		}
	}

	fn used_at(
		&self,
		update: u64,
	) -> usize {
		self.delivered_per_update.iter().find(|(at, _)| *at == update).map_or(0, |(_, used)| *used)
	}

	fn first_update_with_room(
		&self,
		earliest: u64,
	) -> u64 {
		let mut update = earliest;
		while self.used_at(update) >= self.capacity_at(update) {
			update += 1;
		}
		update
	}

	fn reserve_slot(
		&mut self,
		update: u64,
	) {
		match self.delivered_per_update.iter_mut().find(|(at, _)| *at == update) {
			Some((_, used)) => *used += 1,
			None => self.delivered_per_update.push((update, 1)),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn last_answer_update(requests: u32) -> u64 {
		let mut queue = AnswerQueue::new();
		(0..requests)
			.map(|token| queue.submit(token, 100, PathStatus::Found, Actor::Zombie) - 100)
			.max()
			.unwrap_or(0)
	}

	#[test]
	fn a_lone_request_is_answered_three_updates_later() {
		assert_eq!(last_answer_update(1), 3);
		assert_eq!(last_answer_update(5), 3);
	}

	#[test]
	fn bursts_follow_the_measured_delays() {
		// spec N15: 10 requests 4 updates, 20 requests 6, 40 requests 11
		assert_eq!(last_answer_update(10), 4);
		assert_eq!(last_answer_update(20), 6);
		assert_eq!(last_answer_update(40), 11);
	}

	#[test]
	fn a_failed_request_is_answered_sooner_for_a_zombie() {
		let mut queue = AnswerQueue::new();
		assert_eq!(queue.submit(1, 10, PathStatus::Failed, Actor::Zombie), 12);
		let mut queue = AnswerQueue::new();
		assert_eq!(queue.submit(1, 10, PathStatus::Failed, Actor::Player), 13);
	}

	#[test]
	fn answers_are_taken_once_in_submission_order() {
		let mut queue = AnswerQueue::new();
		for token in 0..12u32 {
			queue.submit(token, 0, PathStatus::Found, Actor::Player);
		}
		assert!(queue.take_due(2).is_empty());
		assert_eq!(queue.take_due(3), (0..8).collect::<Vec<_>>());
		assert_eq!(queue.take_due(4), vec![8, 9, 10, 11]);
		assert_eq!(queue.in_flight(), 0);
	}
}
