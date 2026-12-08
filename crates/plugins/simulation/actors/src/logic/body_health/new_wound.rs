//! The numbers a new wound sets on a part (spec injury-medicine W1 to W4).
//!
//! A draw is a number from 0 to 1 taken from the caller's stream; every interval of the table is `low + (high - low) x draw`.

use pz_core::WorldRng;

use crate::ecs::components::known_traits::KnownTraits;
use crate::logic::body_health::danger_options::Transmission;
use crate::logic::body_health::zombie_infection::makes_fake_infection;
use crate::logic::body_parts::{BodyPart, PartInjury};

/// W4: `InjurySeverity` 1, 2 and 3 multiply the healing times by these and the pain by `PAIN_BY_SEVERITY`.
pub(super) const TIME_BY_SEVERITY: [f32; 3] = [0.5, 1.0, 1.5];
pub(super) const PAIN_BY_SEVERITY: [f32; 3] = [0.7, 1.0, 1.3];
/// W1: the time of each kind by healing trait: (none, Fast Healer, Slow Healer), each (low, high).
const SCRATCH_TIME: [(f32, f32); 3] = [(7.0, 15.0), (4.0, 10.0), (15.0, 25.0)];
const LACERATION_TIME: [(f32, f32); 3] = [(10.0, 20.0), (5.0, 10.0), (20.0, 30.0)];
const BITE_TIME: [(f32, f32); 3] = [(50.0, 80.0), (30.0, 50.0), (80.0, 150.0)];
/// W1: a laceration's bleeding time is the part's factor times the severity times the time times a draw in this interval.
const LACERATION_BLEEDING: (f32, f32) = (0.14, 0.20);
/// W1: a bite's is the part's factor times the severity times a draw in this interval.
const BITE_BLEEDING: (f32, f32) = (1.5, 3.0);
/// W1: a bite's pain.
const BITE_PAIN: f32 = 50.0;
/// W1: the chance that a scratch or laceration infects (zombie variant), under `Transmission` 1 and 3.
const SCRATCH_INFECTION: f64 = 0.07;
const LACERATION_INFECTION: f64 = 0.25;

/// A healing trait of the victim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Healer {
	#[default]
	Ordinary,
	Fast,
	Slow,
}

/// The identifiers of the traits that change the healing times.
const FAST_HEALER: &str = "base:fasthealer";
const SLOW_HEALER: &str = "base:slowhealer";

impl Healer {
	/// The healing trait among a character's traits.
	pub fn of_traits(known: &KnownTraits) -> Healer {
		if known.has(FAST_HEALER) {
			Healer::Fast
		} else if known.has(SLOW_HEALER) {
			Healer::Slow
		} else {
			Healer::Ordinary
		}
	}

	pub(super) fn slot(self) -> usize {
		self as usize
	}
}

/// What changes the numbers of a new wound besides the part: the victim's trait and the sandbox options.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WoundSetting {
	pub healer: Healer,
	pub injury_severity: u8,
	pub transmission: Transmission,
	/// `ZombieLore.Mortality`: option 7 makes a fake infection of what would infect (player-danger DG12).
	pub mortality: u8,
}

pub(super) fn severity_slot(severity: u8) -> usize {
	usize::from(severity.clamp(1, 3)) - 1
}

pub(super) fn between(
	(low, high): (f32, f32),
	draw: f64,
) -> f32 {
	low + (high - low) * draw as f32
}

pub(super) fn infects(
	setting: &WoundSetting,
	chance: f64,
	rng: &mut WorldRng,
) -> bool {
	match setting.transmission {
		Transmission::BloodAndSaliva | Transmission::Everyone => rng.unit_f64() < chance,
		Transmission::SalivaOnly | Transmission::None => false,
	}
}

/// DG12: a wound that infects marks its part infected, or fake-infected under the mortality option that makes no real infection.
fn mark_infected(
	injury: &mut PartInjury,
	setting: &WoundSetting,
	infected: bool,
) {
	if !infected {
		return;
	}
	if makes_fake_infection(setting.mortality) {
		injury.fake_infected = true;
	} else {
		injury.zombie_infected = true;
	}
}

/// W1: a scratch of a zombie: its time, and the zombie infection with chance 7 percent.
pub fn make_scratch(
	injury: &mut PartInjury,
	setting: &WoundSetting,
	rng: &mut WorldRng,
) {
	let time = TIME_BY_SEVERITY[severity_slot(setting.injury_severity)];
	injury.scratch_time = time * between(SCRATCH_TIME[setting.healer.slot()], rng.unit_f64());
	let infected = infects(setting, SCRATCH_INFECTION, rng);
	mark_infected(injury, setting, infected);
	injury.scratched = true;
	injury.bandage_xp_due = true;
}

/// W1, W3: a laceration of a zombie: its time, a bleeding time from the part's factor, and the zombie infection with chance 25 percent.
pub fn make_laceration(
	injury: &mut PartInjury,
	part: BodyPart,
	setting: &WoundSetting,
	rng: &mut WorldRng,
) {
	let severity = TIME_BY_SEVERITY[severity_slot(setting.injury_severity)];
	injury.cut_time = severity * between(LACERATION_TIME[setting.healer.slot()], rng.unit_f64());
	injury.bleeding_time = part.bleeding_factor()
		* severity
		* injury.cut_time
		* between(LACERATION_BLEEDING, rng.unit_f64());
	injury.bleeding = true;
	let infected = infects(setting, LACERATION_INFECTION, rng);
	mark_infected(injury, setting, infected);
	injury.cut = true;
	injury.bandage_xp_due = true;
	injury.stitch_xp_due = true;
}

/// W1, W3: a bite: its time, a pain of 50, a bleeding time from the part's factor, and the zombie infection at once unless nothing infects.
pub fn make_bite(
	injury: &mut PartInjury,
	part: BodyPart,
	setting: &WoundSetting,
	rng: &mut WorldRng,
) {
	let slot = severity_slot(setting.injury_severity);
	injury.bite_time = between(BITE_TIME[setting.healer.slot()], rng.unit_f64());
	injury.additional_pain += BITE_PAIN * PAIN_BY_SEVERITY[slot];
	injury.bleeding_time =
		part.bleeding_factor() * TIME_BY_SEVERITY[slot] * between(BITE_BLEEDING, rng.unit_f64());
	injury.bleeding = true;
	mark_infected(injury, setting, setting.transmission != Transmission::None);
	injury.bitten = true;
	injury.bandage_xp_due = true;
}

#[cfg(test)]
mod tests {
	use super::*;

	fn stock() -> WoundSetting {
		WoundSetting {
			healer: Healer::Ordinary,
			injury_severity: 2,
			transmission: Transmission::BloodAndSaliva,
			mortality: 5,
		}
	}

	// ledger: sim.body.wound.001
	// spec W1: a scratch time 7 to 15, a laceration 10 to 20 with a bleeding time of part factor x time x 0.14 to 0.20, a bite 50 to 80 with
	// a pain of 50 and a bleeding time of factor x 1.5 to 3.0.
	#[test]
	fn the_numbers_are_inside_the_intervals_of_w1() {
		let mut rng = WorldRng::from_seed(3);
		for _ in 0..2_000 {
			let (mut scratch, mut cut, mut bite) = Default::default();
			make_scratch(&mut scratch, &stock(), &mut rng);
			assert!((7.0..=15.0).contains(&scratch.scratch_time));
			let part = BodyPart::TorsoUpper;
			make_laceration(&mut cut, part, &stock(), &mut rng);
			assert!((10.0..=20.0).contains(&cut.cut_time));
			let bleeding = cut.bleeding_time / (2.5 * cut.cut_time);
			assert!((0.1399..=0.2001).contains(&bleeding), "{bleeding}");
			make_bite(&mut bite, part, &stock(), &mut rng);
			assert!((50.0..=80.0).contains(&bite.bite_time) && bite.additional_pain == 50.0);
			assert!((3.74..=7.51).contains(&bite.bleeding_time), "{}", bite.bleeding_time);
			assert!(bite.zombie_infected);
		}
	}

	// spec W1: 17,000 zombie scratches gave 1,187 infected (7 percent), lacerations 25 percent.
	#[test]
	fn a_scratch_infects_in_seven_percent_and_a_laceration_in_a_quarter() {
		let mut rng = WorldRng::from_seed(4);
		let (mut scratches, mut cuts) = (0, 0);
		for _ in 0..40_000 {
			let (mut scratch, mut cut) = (PartInjury::default(), PartInjury::default());
			make_scratch(&mut scratch, &stock(), &mut rng);
			make_laceration(&mut cut, BodyPart::HandLeft, &stock(), &mut rng);
			scratches += usize::from(scratch.zombie_infected);
			cuts += usize::from(cut.zombie_infected);
		}
		assert!((2_600..3_000).contains(&scratches), "{scratches}");
		assert!((9_700..10_300).contains(&cuts), "{cuts}");
	}

	// spec I6: with Transmission 2 only a bite infects, with 4 nothing, not even a bite; with 3 as with 1.
	#[test]
	fn the_transmission_option_decides_which_wounds_infect() {
		let mut rng = WorldRng::from_seed(5);
		for (transmission, bite_infects, others_infect) in [
			(Transmission::SalivaOnly, true, false),
			(Transmission::None, false, false),
			(Transmission::Everyone, true, true),
		] {
			let setting = WoundSetting {
				transmission,
				..stock()
			};
			let mut bite = PartInjury::default();
			make_bite(&mut bite, BodyPart::HandLeft, &setting, &mut rng);
			assert_eq!(bite.zombie_infected, bite_infects);
			let infected = (0..2_000).any(|_| {
				let mut cut = PartInjury::default();
				make_laceration(&mut cut, BodyPart::HandLeft, &setting, &mut rng);
				cut.zombie_infected
			});
			assert_eq!(infected, others_infect);
		}
	}

	// spec W4: severity 1 halves the healing time and 3 raises it by half; Fast Healer shortens a scratch to 4 to 10, Slow Healer to 15 to 25.
	#[test]
	fn severity_and_healing_traits_change_the_times() {
		let mut rng = WorldRng::from_seed(6);
		let mut scratch = PartInjury::default();
		let gentle = WoundSetting {
			injury_severity: 1,
			..stock()
		};
		make_scratch(&mut scratch, &gentle, &mut rng);
		assert!((3.5..=7.5).contains(&scratch.scratch_time));
		let slow = WoundSetting {
			healer: Healer::Slow,
			..stock()
		};
		make_scratch(&mut scratch, &slow, &mut rng);
		assert!((15.0..=25.0).contains(&scratch.scratch_time));
	}
}
