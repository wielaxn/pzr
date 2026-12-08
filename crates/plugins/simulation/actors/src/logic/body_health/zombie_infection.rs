//! The zombie infection of a body: when it starts, how long it takes, what it does to health on the way and at its end (spec player-danger DG12;
//! measured by probe DANGER-PROBE-5 as P5.1 to P5.7).

use pz_core::WorldRng;

use crate::ecs::components::known_traits::KnownTraits;
use crate::logic::body_parts::Injuries;

/// DG12: the `Mortality` option values with a short or no infection: 1 kills at once, 7 only makes a fever.
const MORTALITY_INSTANT: u8 = 1;
const MORTALITY_FAKE: u8 = 7;
/// DG12: the duration drawn for each `Mortality`, `U(low, high)`, in seconds for 2 and 3 and in hours for the others.
const SECONDS_PER_HOUR: f64 = 3600.0;
const DURATION_RANGES_HOURS: [(u8, f64, f64); 5] = [
	(2, 0.0, 30.0 / SECONDS_PER_HOUR),
	(3, 30.0 / SECONDS_PER_HOUR, 60.0 / SECONDS_PER_HOUR),
	(4, 3.0, 12.0),
	(5, 48.0, 72.0),
	(6, 168.0, 336.0),
];
/// DG12: Resilient lengthens the duration, Prone to Illness shortens it (measured on every Mortality: P5.2).
const RESILIENT_FACTOR: f64 = 1.25;
const PRONE_TO_ILLNESS_FACTOR: f64 = 0.75;
/// DG12: the health curve `100 (1 - p^4)` takes hold once it is at or below this.
const CURVE_FROM_HEALTH: f64 = 99.0;
const FULL_HEALTH: f64 = 100.0;
const CURVE_POWER: i32 = 4;
/// DG12: at the end of the duration this many points are taken at once, which kills.
pub const LETHAL_LOSS: f64 = 110.0;
/// The statistic is on a scale of 0 to 100.
const PERCENT: f64 = 100.0;
/// PQ3: the fever grows by this much times the update multiplier, and falls twice as fast once it has reached 100.
const FEVER_GROWTH: f64 = 0.001;
const FEVER_FALL_FACTOR: f64 = 2.0;
const FEVER_TOP: f64 = 100.0;

/// The body's zombie infection: whether it started, when (in the character's hours survived) and how long it lasts.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Infection {
	pub infected: bool,
	pub start_hours: f64,
	pub duration_hours: f64,
	/// The fake infection's fever has reached 100 and is falling.
	pub fever_falling: bool,
}

/// The traits that change the duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InfectionTraits {
	pub resilient: bool,
	pub prone_to_illness: bool,
}

/// The identifiers of the traits that change how long the infection takes.
const RESILIENT: &str = "base:resilient";
const PRONE_TO_ILLNESS: &str = "base:pronetoillness";

/// The traits of a character that change the duration.
pub fn infection_traits_of(known: Option<&KnownTraits>) -> InfectionTraits {
	InfectionTraits {
		resilient: known.is_some_and(|known| known.has(RESILIENT)),
		prone_to_illness: known.is_some_and(|known| known.has(PRONE_TO_ILLNESS)),
	}
}

impl InfectionTraits {
	fn duration_factor(self) -> f64 {
		let resilient = if self.resilient {
			RESILIENT_FACTOR
		} else {
			1.0
		};
		let prone = if self.prone_to_illness {
			PRONE_TO_ILLNESS_FACTOR
		} else {
			1.0
		};
		resilient * prone
	}
}

/// DG12: the duration drawn once, in hours, for the `Mortality` option; `None` for the option that makes no real infection.
pub fn draw_duration_hours(
	mortality: u8,
	traits: InfectionTraits,
	rng: &mut WorldRng,
) -> Option<f64> {
	if mortality == MORTALITY_INSTANT {
		return Some(0.0);
	}
	let (_, low, high) = DURATION_RANGES_HOURS
		.into_iter()
		.find(|(option, ..)| *option == mortality)?;
	Some((low + (high - low) * rng.unit_f64()) * traits.duration_factor())
}

/// Whether a bite marks the infection option 7: a fake infection and a fever instead of the infection.
pub fn makes_fake_infection(mortality: u8) -> bool {
	mortality == MORTALITY_FAKE
}

impl Infection {
	/// DG12: the infection starts at a body update when no infection has started and a part carries the infected flag.
	pub fn start_if_infected_part(
		&mut self,
		injuries: &Injuries,
		hours_survived: f64,
		duration_hours: Option<f64>,
	) {
		let Some(duration) = duration_hours else {
			return;
		};
		if self.infected || !injuries_carry_infection(injuries) {
			return;
		}
		*self = Infection {
			infected: true,
			start_hours: hours_survived,
			duration_hours: duration,
			fever_falling: false,
		};
	}

	/// DG12: the fraction of the duration that has passed, from 0 to 1; an instant infection is over at once.
	pub fn progress(&self, hours_survived: f64) -> f64 {
		if !self.infected {
			return 0.0;
		}
		if self.duration_hours <= 0.0 {
			return 1.0;
		}
		((hours_survived - self.start_hours) / self.duration_hours).clamp(0.0, 1.0)
	}
}

fn injuries_carry_infection(injuries: &Injuries) -> bool {
	crate::logic::body_parts::BodyPart::ALL
		.iter()
		.any(|&part| injuries.part(part).zombie_infected)
}

/// Whether any part is marked fake-infected.
pub fn injuries_carry_fake_infection(injuries: &Injuries) -> bool {
	crate::logic::body_parts::BodyPart::ALL
		.iter()
		.any(|&part| injuries.part(part).fake_infected)
}

/// DG12: the Zombie Infection statistic: 100 times the progress.
pub fn infection_statistic(progress: f64) -> f32 {
	(PERCENT * progress) as f32
}

/// DG12 (measured: within 0.03 points at every p from 0.35 to 0.992): the health the curve allows, `100 (1 - p^4)`, once it is at or below 99.
pub fn health_ceiling(progress: f64) -> Option<f64> {
	let allowed = FULL_HEALTH * (1.0 - progress.powi(CURVE_POWER));
	(allowed <= CURVE_FROM_HEALTH).then_some(allowed)
}

/// PQ3, DG12: the fever of a fake infection after one update: it grows by 0.001 m to 100, then falls at twice that rate to 0 and stays there.
pub fn next_fever(fever: f32, falling: bool, multiplier: f64) -> (f32, bool) {
	let step = FEVER_GROWTH * multiplier;
	if falling {
		return (
			((f64::from(fever) - step * FEVER_FALL_FACTOR).max(0.0)) as f32,
			true,
		);
	}
	let grown = f64::from(fever) + step;
	if grown >= FEVER_TOP {
		(FEVER_TOP as f32, true)
	} else {
		(grown as f32, false)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::body_parts::BodyPart;

	fn bitten() -> Injuries {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::ForearmLeft).zombie_infected = true;
		injuries
	}

	// ledger: sim.danger.infection.curve.001
	// spec DG12 (P5.3): 98.8 at p 0.33, 93.8 at 0.5, 59.0 at 0.8, 34.4 at 0.9, 18.6 at 0.95, 3.9 at 0.99; nothing below p 0.32.
	#[test]
	fn the_health_curve_holds_from_a_third_of_the_duration() {
		assert_eq!(health_ceiling(0.31), None);
		for (progress, health) in [
			(0.33, 98.8),
			(0.5, 93.75),
			(0.8, 59.04),
			(0.9, 34.39),
			(0.95, 18.55),
			(0.99, 3.94),
		] {
			let ceiling = health_ceiling(progress).expect("the curve is on");
			assert!((ceiling - health).abs() < 0.05, "{progress}: {ceiling}");
		}
	}

	// ledger: sim.danger.infection.curve.001
	// spec DG12 (P5.2, 60 draws per Mortality): the duration lies in the interval of the option times the trait factors.
	#[test]
	fn the_duration_follows_the_mortality_option_and_the_traits() {
		let mut rng = WorldRng::from_seed(41);
		let plain = InfectionTraits::default();
		assert_eq!(draw_duration_hours(1, plain, &mut rng), Some(0.0));
		assert_eq!(draw_duration_hours(7, plain, &mut rng), None);
		for (option, low, high) in DURATION_RANGES_HOURS {
			for (traits, factor) in [
				(plain, 1.0),
				(
					InfectionTraits {
						resilient: true,
						..plain
					},
					1.25,
				),
				(
					InfectionTraits {
						prone_to_illness: true,
						..plain
					},
					0.75,
				),
			] {
				for _ in 0..200 {
					let hours = draw_duration_hours(option, traits, &mut rng).expect("a duration");
					assert!(
						(low * factor..=high * factor).contains(&hours),
						"{option}: {hours}"
					);
				}
			}
		}
	}

	// ledger: sim.danger.infection.curve.001
	// spec DG12 (P5.6): a body with no infected part is never infected; the start is the hours survived at the first update that finds one,
	// and the duration is drawn once.
	#[test]
	fn the_infection_starts_once_at_the_hours_survived() {
		let mut infection = Infection::default();
		infection.start_if_infected_part(&Injuries::new(), 5.0, Some(60.0));
		assert!(!infection.infected);
		infection.start_if_infected_part(&bitten(), 7.5, Some(60.0));
		assert_eq!(
			(
				infection.infected,
				infection.start_hours,
				infection.duration_hours
			),
			(true, 7.5, 60.0)
		);
		infection.start_if_infected_part(&bitten(), 9.0, Some(10.0));
		assert_eq!(
			(infection.start_hours, infection.duration_hours),
			(7.5, 60.0)
		);
		assert!((infection.progress(37.5) - 0.5).abs() < 1e-12);
		assert_eq!(infection.progress(500.0), 1.0);
	}

	// spec DG12 (P5.1): Mortality 1 has no duration, so the infection is over at its first update.
	#[test]
	fn an_instant_infection_is_over_at_once() {
		let mut infection = Infection::default();
		infection.start_if_infected_part(&bitten(), 1.0, Some(0.0));
		assert_eq!(infection.progress(1.0), 1.0);
	}

	// ledger: sim.danger.infection.fake.001
	// spec PQ3, DG12 (P5.7): the fever grows 0.001 m an update to 100, then falls twice as fast to 0 and stays there.
	#[test]
	fn the_fake_infections_fever_rises_and_falls_at_twice_the_rate() {
		let (mut fever, mut falling) = (0.0_f32, false);
		let mut peak = 0.0_f32;
		let mut updates = 0;
		while updates < 100_000 && !(falling && fever == 0.0) {
			(fever, falling) = next_fever(fever, falling, 30.0);
			peak = peak.max(fever);
			updates += 1;
		}
		assert_eq!(peak, 100.0);
		// 100 / (0.001 x 30) = 3,334 updates up and half as many down (measured: about 3,300 up and 4,770 in all at m = 30)
		assert!((4_900..5_100).contains(&updates), "{updates}");
	}
}
