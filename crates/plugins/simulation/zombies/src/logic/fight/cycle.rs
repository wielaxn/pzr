//! The cycle of a fight: lunge, attack (again and again), stagger back, knock-down and eating (spec `sim/client-rates.md` Z3 to Z5).
//!
//! The order of a chase is idle, walk toward, lunge until contact, attack, then stagger back or eat body between attacks (Z5, F1). Hits and knock-downs
//! put a zombie in the stagger-back or falling states from outside (the systems that apply the client's reports); this module moves a
//! zombie on when the time of its state is up.

use pz_core::{Tick, TickRate};

use super::state::FightState;
use super::tunables::FightTunables;
use crate::logic::stats::SpeedKind;

/// The slack in squares when a distance is compared with the contact distance: a lunge stops exactly at contact, and positions far from the map's
/// origin (ten thousand squares) carry rounding of that order.
pub const CONTACT_TOLERANCE: f64 = 1e-6;

/// What the cycle reads of the clock.
#[derive(Debug, Clone, Copy)]
pub struct FightClock {
	pub now: Tick,
	pub rate: TickRate,
}

impl FightClock {
	/// The tick that is `seconds` from now.
	pub fn after(
		&self,
		seconds: f64,
	) -> Tick {
		self.after_tick(self.now, seconds)
	}

	/// The tick that is `seconds` after `start`.
	pub fn after_tick(
		&self,
		start: Tick,
		seconds: f64,
	) -> Tick {
		let ticks = Tick::from_seconds(seconds.max(0.0), self.rate).map_or(0, |ticks| ticks.0);
		Tick(start.0 + ticks)
	}

	/// Whether the state that ends at `until` is over.
	pub fn is_over(
		&self,
		until: Tick,
	) -> bool {
		self.now >= until
	}
}

/// The target of a zombie as the cycle sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TargetView {
	/// Flat distance in squares, on the same level (a target on another level is not given).
	pub distance: f64,
	/// The target is down: a zombie eats it instead of chasing it.
	pub down: bool,
	/// The target is alive and held on the floor: a zombie walks up to it and does nothing (ZC-RUN-1: 16 of 16 never attacked, none ate).
	pub held_down: bool,
	/// A wall or a closed door lies between the zombie and the target: no attack starts (ZC-RUN-1: 32 of 32 stopped, also inside 0.72 squares).
	pub blocked: bool,
}

/// The state after tick `clock.now`, for a zombie of `kind` in `state` with `target` (or none).
pub fn next_state(
	state: FightState,
	kind: SpeedKind,
	target: Option<TargetView>,
	clock: FightClock,
	tunables: &FightTunables,
) -> FightState {
	let begin = || begin(kind, target, clock, tunables);
	match state {
		FightState::Free | FightState::Lunging => begin(),
		FightState::Attacking {
			until,
			..
		} if clock.is_over(until) => begin(),
		FightState::Eating {
			..
		} if !keeps_eating(kind, target, tunables) => begin(),
		FightState::StaggeredBack {
			until,
			..
		}
		| FightState::GettingUp {
			until,
		} if clock.is_over(until) => FightState::Free,
		FightState::Falling {
			until,
			lies_for_s,
		} if clock.is_over(until) => FightState::Lying {
			until: clock.after(lies_for_s),
		},
		FightState::Lying {
			until,
		} if clock.is_over(until) => FightState::GettingUp {
			until: clock.after(tunables.knockdown.get_up_s),
		},
		unchanged => unchanged,
	}
}

/// F1: what a zombie free to fight does about its target. Beyond the lunge's start it does nothing; from there to contact it lunges;
/// in contact it attacks a standing target (the lunge ends in the attack at the same distance) and eats a downed one. A wall or a closed door
/// between them, or a target held down alive, stops the attack from starting (ZC1, ZC2).
fn begin(
	kind: SpeedKind,
	target: Option<TargetView>,
	clock: FightClock,
	tunables: &FightTunables,
) -> FightState {
	let Some(target) =
		target.filter(|target| target.distance <= tunables.lunge.start_distance(kind))
	else {
		return FightState::Free;
	};
	if target.distance > tunables.lunge.contact_distance(kind) + CONTACT_TOLERANCE {
		return FightState::Lunging;
	}
	if target.blocked || target.held_down {
		return FightState::Free;
	}
	if target.down {
		return FightState::Eating {
			since: clock.now,
		};
	}
	FightState::Attacking {
		since: clock.now,
		until: clock.after(tunables.attack_cycle_s),
	}
}

/// F8: a zombie goes on eating while the body it eats is down and it is in contact with it.
fn keeps_eating(
	kind: SpeedKind,
	target: Option<TargetView>,
	tunables: &FightTunables,
) -> bool {
	target.is_some_and(|target| {
		target.down && target.distance <= tunables.lunge.contact_distance(kind) + CONTACT_TOLERANCE
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_core::CLIENT_TICK_RATE;

	fn clock(now: u64) -> FightClock {
		FightClock {
			now: Tick(now),
			rate: CLIENT_TICK_RATE,
		}
	}

	fn target_at(distance: f64) -> Option<TargetView> {
		Some(TargetView {
			distance,
			down: false,
			held_down: false,
			blocked: false,
		})
	}

	fn step_as(
		kind: SpeedKind,
		state: FightState,
		target: Option<TargetView>,
		now: u64,
	) -> FightState {
		next_state(state, kind, target, clock(now), &FightTunables::default())
	}

	fn step(
		state: FightState,
		target: Option<TargetView>,
		now: u64,
	) -> FightState {
		step_as(SpeedKind::Shambler, state, target, now)
	}

	// spec F1: a zombie lunges from about 3.4 squares (sprinters 3.0 to 3.4), not from 2.
	#[test]
	fn a_zombie_lunges_from_about_three_and_a_half_squares() {
		assert_eq!(step(FightState::Free, target_at(3.5), 0), FightState::Free);
		assert_eq!(step(FightState::Free, target_at(3.4), 0), FightState::Lunging);
		assert_eq!(step(FightState::Free, target_at(2.2), 0), FightState::Lunging);
		let sprinter =
			|distance| step_as(SpeedKind::Sprinter, FightState::Free, target_at(distance), 0);
		assert_eq!(sprinter(3.3), FightState::Free);
		assert_eq!(sprinter(3.1), FightState::Lunging);
	}

	// spec ZC-RUN-1: the attack starts at 0.683 squares for a shambler, 0.631 for a sprinter and 1.001 for a crawler (not 1.3), with no gap.
	#[test]
	fn the_lunge_ends_in_the_attack_at_the_measured_contact_distance() {
		let lunging = FightState::Lunging;
		assert_eq!(step(lunging, target_at(0.7), 10), FightState::Lunging);
		let attack = step(lunging, target_at(0.683), 10);
		assert_eq!(attack.reported_name(), Some("attack"));
		let sprinter = |distance| step_as(SpeedKind::Sprinter, lunging, target_at(distance), 10);
		assert_eq!(sprinter(0.65), FightState::Lunging);
		assert_eq!(sprinter(0.631).reported_name(), Some("attack"));
		let crawler = |distance| step_as(SpeedKind::Crawler, lunging, target_at(distance), 10);
		assert_eq!(crawler(1.05), FightState::Lunging);
		assert_eq!(crawler(1.001).reported_name(), Some("attack"));
	}

	// Positions far from the origin (ten thousand squares) carry rounding: a lunge that stopped at contact still attacks.
	#[test]
	fn rounding_at_contact_does_not_keep_the_zombie_lunging() {
		let attack = step(FightState::Lunging, target_at(0.683 + 1e-9), 10);
		assert_eq!(attack.reported_name(), Some("attack"));
		assert_eq!(step(FightState::Lunging, target_at(0.684), 10), FightState::Lunging);
	}

	// spec ZC-RUN-1: a wall or a closed door between them (32 of 32), or a target held down alive (16 of 16), stops the attack from starting,
	// also at contact; a downed body is still eaten.
	#[test]
	fn no_attack_starts_through_a_wall_or_on_a_target_held_down() {
		let at_contact = |blocked, held_down| {
			let target = TargetView {
				distance: 0.55,
				down: false,
				held_down,
				blocked,
			};
			step(FightState::Free, Some(target), 10)
		};
		assert_eq!(at_contact(false, false).reported_name(), Some("attack"));
		assert_eq!(at_contact(true, false), FightState::Free);
		assert_eq!(at_contact(false, true), FightState::Free);
	}

	// spec F1: a lunge whose target got away or was lost is dropped.
	#[test]
	fn a_lunge_is_dropped_when_the_target_is_lost_or_far() {
		assert_eq!(step(FightState::Lunging, None, 10), FightState::Free);
		assert_eq!(step(FightState::Lunging, target_at(4.0), 10), FightState::Free);
	}

	// spec Z3: attack cycles of 1.32 s one after the other while the target stays in contact; one that stepped away is lunged at again.
	#[test]
	fn attacks_repeat_every_cycle_and_a_target_that_stepped_back_is_lunged_at() {
		let first = step(FightState::Lunging, target_at(0.68), 100);
		assert_eq!(
			first,
			FightState::Attacking {
				since: Tick(100),
				until: Tick(179)
			},
			"1.32 s at 60 a second"
		);
		assert_eq!(step(first, target_at(0.5), 178), first);
		let again = step(first, target_at(0.5), 179);
		assert_eq!(
			again,
			FightState::Attacking {
				since: Tick(179),
				until: Tick(258)
			}
		);
		assert_eq!(step(again, target_at(1.5), 258), FightState::Lunging);
	}

	// spec F2: fall, lie for the time drawn at the knock-down, get up 2.40 s, then the chase goes on.
	#[test]
	fn a_knocked_down_zombie_falls_lies_gets_up_and_is_free_again() {
		let fall = FightState::Falling {
			until: Tick(70),
			lies_for_s: 2.3,
		};
		let mut seen = vec![(0, fall)];
		let mut state = fall;
		for now in 1..=600 {
			let next = step(state, None, now);
			if next != state {
				seen.push((now, next));
			}
			state = next;
		}
		let names: Vec<_> = seen.iter().map(|(_, state)| state.reported_name()).collect();
		assert_eq!(names, [Some("fall down"), Some("on ground"), Some("get up"), None]);
		assert_eq!(seen[1].0, 70);
		assert_eq!(seen[2].0 - seen[1].0, 138, "2.3 s");
		assert_eq!(seen[3].0 - seen[2].0, 144, "2.40 s");
	}

	// spec F8: a downed target in contact is eaten without a break; the start of eating is kept.
	#[test]
	fn a_zombie_in_contact_with_a_downed_target_eats_it_until_it_is_gone() {
		let downed = Some(TargetView {
			distance: 0.5,
			down: true,
			held_down: false,
			blocked: false,
		});
		let eating = step(FightState::Free, downed, 30);
		assert_eq!(
			eating,
			FightState::Eating {
				since: Tick(30)
			}
		);
		assert_eq!(step(eating, downed, 2400), eating, "no break");
		assert_eq!(step(eating, None, 2400), FightState::Free);
	}

	#[test]
	fn a_zombie_far_from_its_target_or_with_none_stays_free() {
		assert_eq!(step(FightState::Free, target_at(5.0), 0), FightState::Free);
		assert_eq!(step(FightState::Free, None, 0), FightState::Free);
	}

	#[test]
	fn a_staggered_zombie_is_free_when_the_stagger_is_over() {
		let staggered = FightState::StaggeredBack {
			until: Tick(41),
			away: (1.0, 0.0),
		};
		assert_eq!(step(staggered, target_at(1.0), 40), staggered);
		assert_eq!(step(staggered, target_at(1.0), 41), FightState::Free);
	}

	#[test]
	fn a_dead_zombie_stays_dead() {
		assert_eq!(step(FightState::Dead, target_at(1.0), 10), FightState::Dead);
	}
}
