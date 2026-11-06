//! The packets the server sends on its own, with their cadence.
//!
//! The cadences are the stock server's, measured in captures: clock sync every 10 s with the first at 5.6 s after the
//! connection (packets-first-set P2.6); body-part health every 0.5 s, stats every 1 s, movement injuries and damage
//! every 2 s (simulation-ownership H1); drug effects and experience every 1 s (packets-first-set P2.3, P2.5); the zombie
//! list every 2.2 s (simulation-ownership Z5); a climate update about every 30 s (packets-first-set P2.13).

use crate::clock::Millis;

/// Where a periodic packet's body comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
	/// The server builds the clock sync from the world clock.
	ClockSync,
	/// The server sends an empty zombie list: the stub has no zombies.
	EmptyZombieList,
	/// The content supplies the body.
	Content,
}

/// One repeating packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Periodic {
	pub(super) type_id: u16,
	pub(super) every: Millis,
	pub(super) source: Source,
	/// True when it runs from the connection on; false when it starts when the player enters the world.
	from_connection: bool,
	/// Time after the start of the first send; later ones follow every `every`.
	first_after: Millis,
}

/// Clock sync: first send 5.6 s after the connection, then every 10 s (spec P2.6).
const CLOCK_SYNC: Periodic = Periodic {
	type_id: 106,
	every: 10_000,
	source: Source::ClockSync,
	from_connection: true,
	first_after: 5_600,
};

const fn in_world(type_id: u16, every: Millis, source: Source) -> Periodic {
	Periodic {
		type_id,
		every,
		source,
		from_connection: false,
		first_after: every,
	}
}

/// Every repeating packet. Body-part health first because it is the fastest.
const PERIODIC: [Periodic; 9] = [
	CLOCK_SYNC,
	in_world(169, 500, Source::Content),
	in_world(168, 1000, Source::Content),
	in_world(171, 1000, Source::Content),
	in_world(172, 1000, Source::Content),
	in_world(167, 2000, Source::Content),
	in_world(170, 2000, Source::Content),
	in_world(45, 2200, Source::EmptyZombieList),
	in_world(191, 30_000, Source::Content),
];

#[derive(Debug)]
struct Entry {
	spec: Periodic,
	next: Option<Millis>,
}

/// The repeating packets of one client and when each is next due.
#[derive(Debug)]
pub(super) struct Schedule {
	entries: Vec<Entry>,
}

impl Schedule {
	/// The schedule of a client that connected at `now`: only the packets that run from the connection are armed.
	pub(super) fn new(now: Millis) -> Self {
		let entries = PERIODIC
			.iter()
			.map(|spec| Entry {
				spec: *spec,
				next: spec.from_connection.then_some(now + spec.first_after),
			})
			.collect();
		Self { entries }
	}

	/// The player entered the world at `now`: arms the packets that run in the world.
	pub(super) fn start_world(&mut self, now: Millis) {
		for entry in self.entries.iter_mut().filter(|e| !e.spec.from_connection) {
			entry.next = Some(now + entry.spec.first_after);
		}
	}

	/// The earliest time anything is due.
	pub(super) fn next_due(&self) -> Option<Millis> {
		self.entries.iter().filter_map(|e| e.next).min()
	}

	/// The packets due at `now`, each moved on by its period (a long stall sends one, not a burst).
	pub(super) fn take_due(&mut self, now: Millis) -> Vec<Periodic> {
		let mut due = Vec::new();
		for entry in &mut self.entries {
			if entry.next.is_some_and(|at| at <= now) {
				due.push(entry.spec);
				entry.next = Some(now + entry.spec.every);
			}
		}
		due
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn only_the_clock_runs_before_the_player_is_in_the_world() {
		let mut schedule = Schedule::new(1000);
		assert_eq!(schedule.next_due(), Some(1000 + 5_600));
		let due = schedule.take_due(1000 + 5_600);
		assert_eq!(due.len(), 1);
		assert_eq!(due[0].type_id, 106);
		assert_eq!(schedule.next_due(), Some(1000 + 5_600 + 10_000));
	}

	#[test]
	fn world_packets_start_one_period_after_entry() {
		let mut schedule = Schedule::new(0);
		schedule.start_world(2_000);
		let due = schedule.take_due(2_500);
		assert_eq!(due.iter().map(|p| p.type_id).collect::<Vec<_>>(), vec![169]);
	}

	#[test]
	fn a_long_stall_sends_each_packet_once() {
		let mut schedule = Schedule::new(0);
		schedule.start_world(0);
		let due = schedule.take_due(60_000);
		assert_eq!(due.len(), PERIODIC.len());
		assert!(schedule.take_due(60_001).is_empty());
	}
}
