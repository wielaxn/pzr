//! Which outfit a new zombie wears (spec `sim/zombie-population.md` P6, P7, P14).
//!
//! The original picks an outfit from the zone definition under the zombie (a table of the game's Lua, 75 entries) and, for room
//! zombies, from the room's own definition. Those tables are not read here; the shares below are what the oracle's stock census
//! runs showed, and only the town zone was exercised (QUESTIONS `sim.pop.zonemix.001`), so one mix serves every zone. When the Lua
//! runtime can read the tables, [`OutfitMix`] is filled from them and these shares stay as the fallback.
//!
//! The shares are counts from 46 census runs of the stock server at the stock options and the settings that moved no outfit
//! (labels `B_`, `R_`, `M_`, `T_`, `H_`, `A_`, `D_` in `.local/golden/zombies/`). Zombies the census could not name (empty outfit) are left out.

use pz_core::WorldRng;

use super::look::Outfit;

/// Outdoor female zombies by outfit (1,223 of the census runs listed in the module doc).
pub const OUTDOOR_FEMALE: [(&str, u32); 26] = [
	("Generic04", 194),
	("Generic03", 177),
	("Generic_Skirt", 172),
	("Generic02", 172),
	("Generic05", 167),
	("Generic01", 157),
	("DressShort", 36),
	("DressLong", 31),
	("DressNormal", 26),
	("OfficeWorkerSkirt", 15),
	("Young", 14),
	("Retiree", 13),
	("Varsity", 10),
	("Student", 7),
	("Farmer", 5),
	("Cyclist", 5),
	("Swimmer", 4),
	("Ranger", 4),
	("Biker", 3),
	("Evacuee", 2),
	("Golfer", 2),
	("Waiter_Diner", 2),
	("Fireman", 2),
	("Police", 1),
	("Backpacker", 1),
	("Sanitation", 1),
];

/// Outdoor male zombies by outfit (1,150 of the same runs).
pub const OUTDOOR_MALE: [(&str, u32); 24] = [
	("Generic03", 241),
	("Generic04", 206),
	("Generic05", 204),
	("Generic02", 203),
	("Generic01", 195),
	("OfficeWorker", 21),
	("Young", 19),
	("Student", 13),
	("Foreman", 8),
	("Retiree", 8),
	("Farmer", 6),
	("Cyclist", 4),
	("Evacuee", 3),
	("Ranger", 3),
	("Varsity", 3),
	("ConstructionWorker", 2),
	("Biker", 2),
	("AmbulanceDriver", 2),
	("HospitalPatient", 2),
	("Police", 1),
	("Swimmer", 1),
	("Sanitation", 1),
	("Fireman", 1),
	("Golfer", 1),
];

/// Groups of room zombies by outfit: one count per building and outfit in a census (107 groups).
pub const ROOM_GROUPS: [(&str, u32); 31] = [
	("Naked", 24),
	("Generic03", 14),
	("Generic02", 14),
	("Generic01", 12),
	("Bathrobe", 11),
	("Generic05", 10),
	("Police", 10),
	("Generic_Skirt", 10),
	("Generic04", 9),
	("PokerDealer", 8),
	("InmateEscaped", 7),
	("Evacuee", 7),
	("SportsFan", 5),
	("HockeyPsycho", 3),
	("Party", 3),
	("OfficeWorker", 2),
	("Young", 2),
	("DressNormal", 2),
	("Bedroom", 2),
	("Bandit_Early", 2),
	("PrivateMilitia", 2),
	("Cyclist", 1),
	("Groucho", 1),
	("Hobbyist", 1),
	("StripperPink", 1),
	("DressLong", 1),
	("FiremanFullSuit", 1),
	("Ranger", 1),
	("ConstructionWorker", 1),
	("DressShort", 1),
	("Survivalist04", 1),
];

/// A weighted list of outfit names.
#[derive(Debug, Clone, Copy)]
pub struct OutfitMix {
	outdoor_female: &'static [(&'static str, u32)],
	outdoor_male: &'static [(&'static str, u32)],
	room_groups: &'static [(&'static str, u32)],
}

impl Default for OutfitMix {
	/// The measured shares.
	fn default() -> OutfitMix {
		OutfitMix {
			outdoor_female: &OUTDOOR_FEMALE,
			outdoor_male: &OUTDOOR_MALE,
			room_groups: &ROOM_GROUPS,
		}
	}
}

impl OutfitMix {
	/// The outfit of an outdoor zombie of this sex.
	pub fn outdoor(
		&self,
		female: bool,
		rng: &mut WorldRng,
	) -> Outfit {
		let list = if female {
			self.outdoor_female
		} else {
			self.outdoor_male
		};
		pick_weighted(list, rng)
	}

	/// The outfit a whole group of room zombies in one building wears (the groups wore one outfit each, P6).
	pub fn room_group(
		&self,
		rng: &mut WorldRng,
	) -> Outfit {
		pick_weighted(self.room_groups, rng)
	}
}

fn pick_weighted(
	list: &[(&str, u32)],
	rng: &mut WorldRng,
) -> Outfit {
	let total: u64 = list.iter().map(|&(_, weight)| u64::from(weight)).sum();
	let mut ticket = rng.below(total);
	for &(name, weight) in list {
		if ticket < u64::from(weight) {
			return Outfit(name.to_owned());
		}
		ticket -= u64::from(weight);
	}
	Outfit(String::new())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn about_three_quarters_of_outdoor_zombies_wear_a_generic_outfit() {
		// Expected from P7: the five generic outfits together are 76 percent of 887 stock zombies.
		let mix = OutfitMix::default();
		let mut rng = WorldRng::from_seed(11);
		let draws = 4000;
		let generic = (0..draws)
			.filter(|_| {
				let female = rng.chance(0.52);
				mix.outdoor(female, &mut rng).0.starts_with("Generic0")
			})
			.count();
		let share = generic as f64 / f64::from(draws);
		assert!((0.70..0.82).contains(&share), "{share}");
	}

	#[test]
	fn a_skirt_outfit_is_only_worn_by_women_outdoors() {
		let mix = OutfitMix::default();
		let mut rng = WorldRng::from_seed(12);
		assert!((0..2000).all(|_| mix.outdoor(false, &mut rng).0 != "Generic_Skirt"));
		assert!((0..2000).any(|_| mix.outdoor(true, &mut rng).0 == "Generic_Skirt"));
	}
}
