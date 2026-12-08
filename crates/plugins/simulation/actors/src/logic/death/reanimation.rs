//! Whether a dead player's body stands up as a zombie and after how long (spec player-death PE7).

use pz_core::WorldRng;

use crate::logic::body_health::danger_options::Transmission;

/// PE7: the delay in game hours by the `ZombieLore.Reanimate` option: (least, most).
const SECONDS_PER_HOUR: f64 = 3600.0;
const OPTION_INSTANT: u8 = 1;
const OPTION_HALF_A_MINUTE: u8 = 2;
const OPTION_A_MINUTE: u8 = 3;
const OPTION_HALF_A_DAY: u8 = 4;
const OPTION_TWO_TO_THREE_DAYS: u8 = 5;
const OPTION_ONE_TO_TWO_WEEKS: u8 = 6;
const HALF_A_MINUTE_HOURS: f64 = 30.0 / SECONDS_PER_HOUR;
const A_MINUTE_HOURS: f64 = 60.0 / SECONDS_PER_HOUR;
const HALF_A_DAY_HOURS: f64 = 12.0;
const TWO_DAYS_HOURS: f64 = 48.0;
const THREE_DAYS_HOURS: f64 = 72.0;
const ONE_WEEK_HOURS: f64 = 168.0;
const TWO_WEEKS_HOURS: f64 = 336.0;
/// PE6: a body that will not stand up reads this reanimation time.
pub const NO_REANIMATION: f32 = -1.0;
/// PE7: the Zombie Infection statistic from which a character counts as infected.
const INFECTED_FROM: f32 = 0.001;

/// What decides whether the body stands up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Infection {
	pub zombie_infection: f32,
	pub fake_infection: bool,
}

/// PE7: a body stands up when Transmission is 1 or 2 and the character is infected (and not fake-infected), or when it is 3 (everyone); never for 4.
pub fn stands_up(
	transmission: Transmission,
	infection: Infection,
) -> bool {
	match transmission {
		Transmission::Everyone => true,
		Transmission::None => false,
		Transmission::BloodAndSaliva | Transmission::SalivaOnly => {
			infection.zombie_infection >= INFECTED_FROM && !infection.fake_infection
		}
	}
}

fn interval(
	rng: &mut WorldRng,
	least: f64,
	most: f64,
) -> f64 {
	least + (most - least) * rng.unit_f64()
}

/// PE7: the delay in game hours before the body stands up, drawn at the kill from the interval of the option.
pub fn reanimation_delay_hours(
	option: u8,
	rng: &mut WorldRng,
) -> f64 {
	match option {
		OPTION_INSTANT => 0.0,
		OPTION_HALF_A_MINUTE => interval(rng, 0.0, HALF_A_MINUTE_HOURS),
		OPTION_A_MINUTE => interval(rng, 0.0, A_MINUTE_HOURS),
		OPTION_HALF_A_DAY => interval(rng, 0.0, HALF_A_DAY_HOURS),
		OPTION_TWO_TO_THREE_DAYS => interval(rng, TWO_DAYS_HOURS, THREE_DAYS_HOURS),
		OPTION_ONE_TO_TWO_WEEKS => interval(rng, ONE_WEEK_HOURS, TWO_WEEKS_HOURS),
		_ => 0.0,
	}
}

/// PE6, PE7: the reanimation time the body reads: the delay after the death, or -1 when it does not stand up.
pub fn reanimation_time_of_body(
	transmission: Transmission,
	infection: Infection,
	option: u8,
	rng: &mut WorldRng,
) -> f32 {
	if !stands_up(transmission, infection) {
		return NO_REANIMATION;
	}
	reanimation_delay_hours(option, rng) as f32
}

#[cfg(test)]
mod tests {
	use super::*;

	const INFECTED: Infection = Infection {
		zombie_infection: 50.0,
		fake_infection: false,
	};
	const CLEAN: Infection = Infection {
		zombie_infection: 0.0,
		fake_infection: false,
	};

	// ledger: sim.player.death.reanimate.001
	// spec PE7: 12 draws each: option 1 exactly 0; 2: 0 to 0.00833 h; 3: 0 to 0.0167 h; 4: 0 to 12 h; 5: 48 to 72 h; 6: 168 to 336 h.
	#[test]
	fn the_delay_lies_in_the_interval_of_its_option() {
		let mut rng = WorldRng::from_seed(7);
		for (option, least, most) in [
			(1, 0.0, 0.0),
			(2, 0.0, 0.00833),
			(3, 0.0, 0.0167),
			(4, 0.0, 12.0),
			(5, 48.0, 72.0),
			(6, 168.0, 336.0),
		] {
			for _ in 0..12 {
				let delay = reanimation_delay_hours(option, &mut rng);
				assert!(delay >= least && delay <= most + 1e-4, "option {option}: {delay}");
			}
		}
	}

	// spec PE7: Transmission 3 reanimates every body (infected or not, 12 of 12 each), 4 none, 1 and 2 only the infected and not the fake ones.
	#[test]
	fn the_transmission_option_decides_who_stands_up() {
		let mut rng = WorldRng::from_seed(8);
		for _ in 0..12 {
			assert!(reanimation_time_of_body(Transmission::Everyone, CLEAN, 3, &mut rng) >= 0.0);
			assert!(reanimation_time_of_body(Transmission::Everyone, INFECTED, 3, &mut rng) >= 0.0);
			assert_eq!(
				reanimation_time_of_body(Transmission::None, INFECTED, 3, &mut rng),
				NO_REANIMATION
			);
			assert_eq!(
				reanimation_time_of_body(Transmission::BloodAndSaliva, CLEAN, 3, &mut rng),
				NO_REANIMATION
			);
			assert!(
				reanimation_time_of_body(Transmission::SalivaOnly, INFECTED, 3, &mut rng) >= 0.0
			);
		}
		let fake = Infection {
			fake_infection: true,
			..INFECTED
		};
		assert!(!stands_up(Transmission::BloodAndSaliva, fake));
	}
}
