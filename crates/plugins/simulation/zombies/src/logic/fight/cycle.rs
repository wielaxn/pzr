//! The cycle of a fight: lunge, attack (again and again), stagger back, knock-down and eating (spec `sim/client-rates.md` Z3 to Z5,
//! `sim/zombie-crowd.md` CR5, CR7).
//!
//! The order of a chase is idle, walk toward, lunge until contact, attack, then step back or attack again, or eat body (Z5, F1). Hits and knock-downs
//! put a zombie in the stagger-back or falling states from outside (the systems that apply the client's reports); this module moves a
//! zombie on when the time of its state is up.

use pz_core::{Tick, TickRate};

use super::state::{Away, AttackPlan, FightState};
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

	/// The seconds from tick `start` to now.
	pub fn seconds_since(
		&self,
		start: Tick,
	) -> f64 {
		self.now.0.saturating_sub(start.0) as f64 / f64::from(self.rate.per_second())
	}
}

/// What a zombie's target has around it: the other zombies at the same target and the roll that decides the zombie's next attack.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrowdView {
	/// The zombies that lunge or attack at the target, this one included.
	pub attackers: u32,
	/// The zombies that eat the target's body.
	pub eaters: u32,
	/// A draw in `[0, 1)` for whether this zombie steps back after the attack it begins now.
	pub step_back_roll: f64,
}

impl CrowdView {
	/// A zombie alone at its target, with a roll that never steps back.
	pub const ALONE: CrowdView = CrowdView {
		attackers: 1,
		eaters: 0,
		step_back_roll: 1.0,
	};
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
	/// The unit vector from the target to the zombie: the way a zombie steps back.
	pub away: Away,
	pub crowd: CrowdView,
}

/// The state after tick `clock.now`, for a zombie of `kind` in `state` with `target` (or none).
pub fn next_state(
	state: FightState,
	kind: SpeedKind,
	target: Option<TargetView>,
	clock: FightClock,
	tunables: &FightTunables,
) -> FightState {
	let begin = |lunge: Option<Tick>| begin(kind, target, clock, tunables, lunge);
	match state {
		FightState::Free => begin(None),
		FightState::Lunging {
			since,
		} => begin(Some(since)),
		FightState::Attacking {
			until,
			plan,
			..
		} if clock.is_over(until) => after_attack(plan, target, clock, tunables).unwrap_or_else(|| begin(None)),
		FightState::Recovering {
			until,
		} if clock.is_over(until) => begin(None),
		FightState::Eating {
			..
		} if !keeps_eating(kind, target, tunables) => begin(None),
		FightState::StaggeredBack {
			until,
			after_attack: true,
			..
		} if clock.is_over(until) => FightState::Recovering {
			until: clock.after(tunables.crowd.turn_after_step_back_s),
		},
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

/// CR5: what follows an attack that ran its time: the step back the attack was planned with, a short turn before the next attack, or nothing
/// decided here (`None`) when the target is gone.
fn after_attack(
	plan: AttackPlan,
	target: Option<TargetView>,
	clock: FightClock,
	tunables: &FightTunables,
) -> Option<FightState> {
	let target = target?;
	Some(if plan.steps_back_after {
		FightState::StaggeredBack {
			until: clock.after(tunables.stagger.duration_s),
			away: target.away,
			after_attack: true,
		}
	} else {
		FightState::Recovering {
			until: clock.after(tunables.crowd.turn_after_attack_s),
		}
	})
}

/// F1: what a zombie free to fight does about its target. Beyond the lunge's start it does nothing; from there to contact it lunges;
/// in contact it attacks a standing target (the lunge ends in the attack at the same distance) and eats a downed one. A wall or a closed door
/// between them, or a target held down alive, stops the attack from starting (ZC1, ZC2). A body already eaten by the most zombies is only
/// stood beside (CR7).
fn begin(
	kind: SpeedKind,
	target: Option<TargetView>,
	clock: FightClock,
	tunables: &FightTunables,
	lunge: Option<Tick>,
) -> FightState {
	let Some(target) =
		target.filter(|target| target.distance <= tunables.lunge.start_distance(kind))
	else {
		return FightState::Free;
	};
	if target.distance > tunables.lunge.contact_distance(kind) + CONTACT_TOLERANCE {
		return FightState::Lunging {
			since: lunge.unwrap_or(clock.now),
		};
	}
	if target.blocked || target.held_down {
		return FightState::Free;
	}
	if target.down {
		return begin_eating(target, clock, tunables);
	}
	begin_attack(target, clock, tunables, lunge.is_some())
}

fn begin_eating(
	target: TargetView,
	clock: FightClock,
	tunables: &FightTunables,
) -> FightState {
	if target.crowd.eaters >= tunables.crowd.eaters_at_most {
		return FightState::Free;
	}
	FightState::Eating {
		since: clock.now,
	}
}

// pzr:dev D1711 whether the zombie steps back after an attack is drawn at its start with a chance that falls with the zombies at the target (fitted); the stock's reason is not known
/// CR5: a new attack: whether it closes in on the target (it ends a lunge) and whether the zombie steps back after it, which cuts the attack short.
fn begin_attack(
	target: TargetView,
	clock: FightClock,
	tunables: &FightTunables,
	from_lunge: bool,
) -> FightState {
	let crowd = &tunables.crowd;
	let steps_back_after = target.crowd.step_back_roll < crowd.step_back_chance(target.crowd.attackers);
	let plan = AttackPlan {
		closes_in: from_lunge,
		steps_back_after,
	};
	let length_s = if steps_back_after {
		crowd.cut_attack_s
	} else {
		tunables.attack_cycle_s
	};
	FightState::Attacking {
		since: clock.now,
		until: clock.after(length_s),
		plan,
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

	fn target_view(
		distance: f64,
		crowd: CrowdView,
	) -> Option<TargetView> {
		Some(TargetView {
			distance,
			down: false,
			held_down: false,
			blocked: false,
			away: (1.0, 0.0),
			crowd,
		})
	}

	fn target_at(distance: f64) -> Option<TargetView> {
		target_view(distance, CrowdView::ALONE)
	}

	fn lunging(since: u64) -> FightState {
		FightState::Lunging {
			since: Tick(since),
		}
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

	fn is_lunging(state: FightState) -> bool {
		matches!(state, FightState::Lunging { .. })
	}

	// spec F1: a zombie lunges from about 3.4 squares (sprinters 3.0 to 3.4), not from 2.
	#[test]
	fn a_zombie_lunges_from_about_three_and_a_half_squares() {
		assert_eq!(step(FightState::Free, target_at(3.5), 0), FightState::Free);
		assert!(is_lunging(step(FightState::Free, target_at(3.4), 0)));
		assert!(is_lunging(step(FightState::Free, target_at(2.2), 0)));
		let sprinter =
			|distance| step_as(SpeedKind::Sprinter, FightState::Free, target_at(distance), 0);
		assert_eq!(sprinter(3.3), FightState::Free);
		assert!(is_lunging(sprinter(3.1)));
	}

	// The lunge keeps the tick it began at while it goes on: the build-up of its speed counts from there.
	#[test]
	fn a_lunge_keeps_the_tick_it_began_at() {
		assert_eq!(step(FightState::Free, target_at(2.0), 7), lunging(7));
		assert_eq!(step(lunging(7), target_at(1.0), 30), lunging(7));
	}

	// spec ZC-RUN-1: the attack starts at 0.683 squares for a shambler, 0.631 for a sprinter and 1.001 for a crawler (not 1.3), with no gap.
	#[test]
	fn the_lunge_ends_in_the_attack_at_the_measured_contact_distance() {
		let lunge = lunging(0);
		assert!(is_lunging(step(lunge, target_at(0.7), 10)));
		let attack = step(lunge, target_at(0.683), 10);
		assert_eq!(attack.reported_name(), Some("attack"));
		let sprinter = |distance| step_as(SpeedKind::Sprinter, lunge, target_at(distance), 10);
		assert!(is_lunging(sprinter(0.65)));
		assert_eq!(sprinter(0.631).reported_name(), Some("attack"));
		let crawler = |distance| step_as(SpeedKind::Crawler, lunge, target_at(distance), 10);
		assert!(is_lunging(crawler(1.05)));
		assert_eq!(crawler(1.001).reported_name(), Some("attack"));
	}

	// Positions far from the origin (ten thousand squares) carry rounding: a lunge that stopped at contact still attacks.
	#[test]
	fn rounding_at_contact_does_not_keep_the_zombie_lunging() {
		let attack = step(lunging(0), target_at(0.683 + 1e-9), 10);
		assert_eq!(attack.reported_name(), Some("attack"));
		assert!(is_lunging(step(lunging(0), target_at(0.684), 10)));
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
				away: (1.0, 0.0),
				crowd: CrowdView::ALONE,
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
		assert_eq!(step(lunging(0), None, 10), FightState::Free);
		assert_eq!(step(lunging(0), target_at(4.0), 10), FightState::Free);
	}

	// spec CR5: an attack lasts 79 updates, then a turn of 3 updates, then the next attack: 82 updates between attack starts.
	#[test]
	fn a_zombie_in_contact_attacks_again_82_updates_after_the_last_start() {
		let first = step(lunging(0), target_at(0.68), 100);
		let FightState::Attacking {
			since,
			until,
			plan,
		} = first
		else {
			panic!("{first:?}");
		};
		assert_eq!((since, until), (Tick(100), Tick(179)), "79 updates");
		assert!(!plan.steps_back_after);
		assert_eq!(step(first, target_at(0.5), 178), first);
		let turning = step(first, target_at(0.5), 179);
		assert_eq!(
			turning,
			FightState::Recovering {
				until: Tick(182)
			}
		);
		assert_eq!(step(turning, target_at(0.5), 181), turning);
		let again = step(turning, target_at(0.5), 182);
		assert!(matches!(again, FightState::Attacking { since: Tick(182), .. }), "{again:?}");
		let mut states = vec![first];
		let mut attack_starts = vec![100];
		for now in 101..=300 {
			let next = step(*states.last().unwrap(), target_at(0.5), now);
			if let FightState::Attacking {
				since,
				..
			} = next
				&& since.0 == now
			{
				attack_starts.push(now);
			}
			states.push(next);
		}
		assert_eq!(&attack_starts[..3], [100, 182, 264]);
	}

	// spec CR1: an attack that begins at the end of a lunge closes in on the target, a sprinter's too; one that repeats in contact does not.
	#[test]
	fn an_attack_that_begins_at_the_end_of_a_lunge_closes_in() {
		let plan_of = |state, kind, distance| match step_as(kind, state, target_at(distance), 10) {
			FightState::Attacking {
				plan,
				..
			} => plan,
			other => panic!("{other:?}"),
		};
		assert!(plan_of(lunging(0), SpeedKind::Shambler, 0.683).closes_in);
		assert!(plan_of(lunging(0), SpeedKind::Sprinter, 0.631).closes_in);
		assert!(!plan_of(FightState::Free, SpeedKind::Shambler, 0.52).closes_in);
		let turning = FightState::Recovering {
			until: Tick(10),
		};
		assert!(!plan_of(turning, SpeedKind::Shambler, 0.52).closes_in);
	}

	// spec CR5: an attack the zombie steps back after lasts 76 updates, and the step back lasts 41 and moves away from the target.
	#[test]
	fn an_attack_planned_with_a_step_back_is_cut_short_and_the_zombie_steps_back() {
		let cut = step(lunging(0), target_view(0.68, CrowdView { step_back_roll: 0.0, ..CrowdView::ALONE }), 100);
		let FightState::Attacking {
			until,
			plan,
			..
		} = cut
		else {
			panic!("{cut:?}");
		};
		assert_eq!(until, Tick(176), "76 updates");
		assert!(plan.steps_back_after);
		let stepping = step(cut, target_at(0.49), 176);
		assert_eq!(
			stepping,
			FightState::StaggeredBack {
				until: Tick(217),
				away: (1.0, 0.0),
				after_attack: true,
			},
			"41 updates"
		);
		let turning = step(stepping, target_at(1.5), 217);
		assert_eq!(
			turning,
			FightState::Recovering {
				until: Tick(221)
			},
			"four updates before the lunge"
		);
		assert!(is_lunging(step(turning, target_at(1.5), 221)));
	}

	// spec CR5: a zombie that is not alone steps back less often.
	#[test]
	fn the_chance_of_stepping_back_falls_with_the_number_of_attackers() {
		let crowd = crate::logic::fight::tunables::CrowdTunables::default();
		assert!((crowd.step_back_chance(1) - 0.49).abs() < 1e-12);
		assert!(crowd.step_back_chance(2) < crowd.step_back_chance(1));
		assert!((crowd.step_back_chance(8) - 0.10).abs() < 0.01);
		assert_eq!(crowd.step_back_chance(0), crowd.step_back_chance(1));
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

	fn downed_target(eaters: u32) -> Option<TargetView> {
		Some(TargetView {
			distance: 0.5,
			down: true,
			held_down: false,
			blocked: false,
			away: (1.0, 0.0),
			crowd: CrowdView {
				eaters,
				..CrowdView::ALONE
			},
		})
	}

	// spec F8: a downed target in contact is eaten without a break; the start of eating is kept.
	#[test]
	fn a_zombie_in_contact_with_a_downed_target_eats_it_until_it_is_gone() {
		let eating = step(FightState::Free, downed_target(0), 30);
		assert_eq!(
			eating,
			FightState::Eating {
				since: Tick(30)
			}
		);
		assert_eq!(step(eating, downed_target(0), 2400), eating, "no break");
		assert_eq!(step(eating, None, 2400), FightState::Free);
	}

	// spec CR7: three zombies eat a body at once, the rest stand beside it; one that eats goes on eating when the count is full.
	#[test]
	fn at_most_three_zombies_eat_a_body() {
		assert_eq!(step(FightState::Free, downed_target(2), 30).reported_name(), Some("eat body"));
		assert_eq!(step(FightState::Free, downed_target(3), 30), FightState::Free);
		let eating = FightState::Eating {
			since: Tick(0),
		};
		assert_eq!(step(eating, downed_target(3), 30), eating);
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
			after_attack: false,
		};
		assert_eq!(step(staggered, target_at(1.0), 40), staggered);
		assert_eq!(step(staggered, target_at(1.0), 41), FightState::Free);
	}

	#[test]
	fn a_dead_zombie_stays_dead() {
		assert_eq!(step(FightState::Dead, target_at(1.0), 10), FightState::Dead);
	}
}
