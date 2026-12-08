//! What the moodles show of a dead character (spec player-danger DG15, body-and-moodles BM7).

use crate::logic::moodles::{MoodleType, Moodles};

/// The level the Dead and Zombie moodles show.
const TOP_LEVEL: u8 = 4;
/// DG15: the Zombie Infection statistic from which a dead character counts as infected.
const INFECTED_FROM: f32 = 0.001;

/// DG15: every moodle but Dead and Zombie reads 0; Dead reads 4 unless the character is infected (the infection statistic at least 0.001 and not
/// the fake one), then Zombie reads 4.
pub fn show_dead_moodles(
	moodles: &mut Moodles,
	zombie_infection: f32,
	fake_infection: bool,
) {
	for moodle in MoodleType::ALL {
		moodles.set_level(moodle, 0);
	}
	let infected = zombie_infection >= INFECTED_FROM && !fake_infection;
	moodles.set_level(
		if infected {
			MoodleType::Zombie
		} else {
			MoodleType::Dead
		},
		TOP_LEVEL,
	);
}

#[cfg(test)]
mod tests {
	use super::*;

	// ledger: sim.danger.moodle.dead.001
	// spec DG15: Dead 4 for a dead character that is not infected, Zombie 4 for a dead infected one, every other moodle 0.
	#[test]
	fn a_dead_character_shows_dead_or_zombie_only() {
		let mut moodles = Moodles::new();
		moodles.set_level(MoodleType::Pain, 3);
		moodles.set_level(MoodleType::Hungry, 2);
		show_dead_moodles(&mut moodles, 0.0, false);
		assert_eq!(moodles.level(MoodleType::Dead), 4);
		assert_eq!(moodles.level(MoodleType::Zombie), 0);
		assert_eq!(moodles.level(MoodleType::Pain) + moodles.level(MoodleType::Hungry), 0);
		show_dead_moodles(&mut moodles, 50.0, false);
		assert_eq!((moodles.level(MoodleType::Dead), moodles.level(MoodleType::Zombie)), (0, 4));
		show_dead_moodles(&mut moodles, 50.0, true);
		assert_eq!(moodles.level(MoodleType::Dead), 4);
	}
}
