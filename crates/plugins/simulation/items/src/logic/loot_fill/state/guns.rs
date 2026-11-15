//! The rounds a firearm a fill spawns holds, and the spare ammunition that comes with it (spec: sim/loot-spawning.md LT18).

use pz_core::WorldRng;

use super::draws::whole_between;
use super::wear::Wear;
use crate::logic::loot_fill::tables::ListFlags;

// pzr:dev D520 the loaded and spare-ammunition shares of firearms follow measured chances pooled by whether the gun takes a magazine; no round is chambered
/// LT18 (measured: 22 firearms of 100 fills, the guns that take no magazine, 0.2 to 0.38): the chance that such a gun of a plain list is loaded.
const LOADED_CHANCE: f64 = 0.28;
/// LT18 (measured: 7 magazine guns of 100 fills, 0.45 to 0.62): the chance that a gun that takes a magazine has one in it.
const MAGAZINE_INSERTED_CHANCE: f64 = 0.52;
/// LT18 (measured: 0.09 of the pistols hold rounds; 0.09 of all against 0.52 with a magazine): the chance that an inserted magazine holds rounds.
const INSERTED_MAGAZINE_LOADED_CHANCE: f64 = 0.17;
/// LT18 (measured: 183 spare magazines of 700 fills): the chance that a magazine gun of a plain list brings a spare magazine.
const SPARE_MAGAZINE_CHANCE: f64 = 0.26;
/// LT18 (measured: 20 of 24 spare magazines full): the chance that a spare magazine of a plain list is full; the rest hold a uniform number of rounds.
const SPARE_MAGAZINE_FULL_CHANCE: f64 = 0.83;
/// LT18 (measured: 339 of 700 and 394 of 1,500 fills): the chance of a box of rounds with a gun that takes a magazine and one that does not.
const BOX_CHANCE_WITH_MAGAZINE: f64 = 0.485;
const BOX_CHANCE_WITHOUT_MAGAZINE: f64 = 0.263;
/// LT18 (measured: 116 of 700 and 475 of 1,500 fills): the chance of a stack of loose rounds, one to four items, with a gun that takes a magazine and
/// one that does not.
const LOOSE_CHANCE_WITH_MAGAZINE: f64 = 0.166;
const LOOSE_CHANCE_WITHOUT_MAGAZINE: f64 = 0.317;
const MOST_LOOSE_ITEMS: i32 = 4;
/// LT18 (measured: 30 of 100 fills with two spare magazines, 1.28 per pistol): a gun-storage list brings a second magazine with this chance.
const STORAGE_SECOND_MAGAZINE_CHANCE: f64 = 0.28;
/// LT18 (measured: 0.15 to 0.37 over 22 guns, mean 0.26): the chance of a box with a gun of a gun-storage list.
const STORAGE_BOX_CHANCE: f64 = 0.26;

/// What a firearm is, as far as the state rules ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GunProfile {
	pub max_ammo: i32,
	/// The script names a magazine type.
	pub takes_magazine: bool,
}

/// What a spawned firearm holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GunState {
	pub rounds: i32,
	pub magazine_inserted: bool,
}

/// What comes with a firearm besides itself.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SpareAmmunition {
	/// The rounds of each spare magazine.
	pub magazines: Vec<i32>,
	pub boxes: u32,
	/// The items of loose rounds.
	pub loose_items: u32,
}

/// Whether the list takes the rounds away: a trash list or one that spawns no ammunition.
fn spawns_no_rounds(
	wear: Wear,
	flags: ListFlags,
) -> bool {
	wear == Wear::Trash || flags.no_ammunition
}

/// LT18: the rounds in the gun and whether its magazine is in.
pub fn gun_at_spawn(
	gun: GunProfile,
	wear: Wear,
	flags: ListFlags,
	rng: &mut WorldRng,
) -> GunState {
	if spawns_no_rounds(wear, flags) {
		return GunState::default();
	}
	if flags.gun_storage {
		return GunState {
			rounds: gun.max_ammo,
			magazine_inserted: gun.takes_magazine,
		};
	}
	if gun.takes_magazine {
		return plain_magazine_gun(gun, rng);
	}
	let loaded = rng.chance(LOADED_CHANCE);
	GunState {
		rounds: if loaded {
			rounds_in_a_loaded_gun(gun, rng)
		} else {
			0
		},
		magazine_inserted: false,
	}
}

fn plain_magazine_gun(
	gun: GunProfile,
	rng: &mut WorldRng,
) -> GunState {
	let inserted = rng.chance(MAGAZINE_INSERTED_CHANCE);
	let loaded = inserted && rng.chance(INSERTED_MAGAZINE_LOADED_CHANCE);
	GunState {
		rounds: if loaded {
			rounds_in_a_loaded_gun(gun, rng)
		} else {
			0
		},
		magazine_inserted: inserted,
	}
}

/// LT18 (measured: 1 to one below the maximum in every case seen, for maximums from 2 to 30): the rounds of a loaded gun.
fn rounds_in_a_loaded_gun(
	gun: GunProfile,
	rng: &mut WorldRng,
) -> i32 {
	whole_between(rng, 1, gun.max_ammo - 1)
}

/// LT18: the spare ammunition a gun brings.
pub fn spares_at_spawn(
	gun: GunProfile,
	magazine_max: i32,
	wear: Wear,
	flags: ListFlags,
	rng: &mut WorldRng,
) -> SpareAmmunition {
	if spawns_no_rounds(wear, flags) {
		return SpareAmmunition::default();
	}
	if flags.gun_storage {
		return storage_spares(gun, magazine_max, rng);
	}
	plain_spares(gun, magazine_max, rng)
}

fn storage_spares(
	gun: GunProfile,
	magazine_max: i32,
	rng: &mut WorldRng,
) -> SpareAmmunition {
	let mut spares = SpareAmmunition {
		boxes: u32::from(rng.chance(STORAGE_BOX_CHANCE)),
		..SpareAmmunition::default()
	};
	if gun.takes_magazine {
		let count = 1 + u32::from(rng.chance(STORAGE_SECOND_MAGAZINE_CHANCE));
		spares.magazines = vec![magazine_max; count as usize];
	}
	spares
}

fn plain_spares(
	gun: GunProfile,
	magazine_max: i32,
	rng: &mut WorldRng,
) -> SpareAmmunition {
	let (box_chance, loose_chance) = if gun.takes_magazine {
		(BOX_CHANCE_WITH_MAGAZINE, LOOSE_CHANCE_WITH_MAGAZINE)
	} else {
		(BOX_CHANCE_WITHOUT_MAGAZINE, LOOSE_CHANCE_WITHOUT_MAGAZINE)
	};
	let mut spares = SpareAmmunition::default();
	if gun.takes_magazine && rng.chance(SPARE_MAGAZINE_CHANCE) {
		spares.magazines.push(spare_magazine_rounds(magazine_max, rng));
	}
	spares.loose_items = if rng.chance(loose_chance) {
		whole_between(rng, 1, MOST_LOOSE_ITEMS) as u32
	} else {
		0
	};
	spares.boxes = u32::from(rng.chance(box_chance));
	spares
}

fn spare_magazine_rounds(
	magazine_max: i32,
	rng: &mut WorldRng,
) -> i32 {
	if rng.chance(SPARE_MAGAZINE_FULL_CHANCE) {
		return magazine_max;
	}
	whole_between(rng, 0, magazine_max - 1)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn pistol() -> GunProfile {
		GunProfile {
			max_ammo: 15,
			takes_magazine: true,
		}
	}

	fn revolver() -> GunProfile {
		GunProfile {
			max_ammo: 6,
			takes_magazine: false,
		}
	}

	fn rng() -> WorldRng {
		WorldRng::from_seed(13)
	}

	#[test]
	fn a_plain_pistol_holds_rounds_one_time_in_eleven_and_a_revolver_a_little_over_one_in_four() {
		let mut rng = rng();
		let n = 30_000;
		let plain = ListFlags::default();
		let pistols = (0..n)
			.filter(|_| gun_at_spawn(pistol(), Wear::Plain, plain, &mut rng).rounds > 0)
			.count();
		let revolvers = (0..n)
			.filter(|_| gun_at_spawn(revolver(), Wear::Plain, plain, &mut rng).rounds > 0)
			.count();
		assert!((pistols as f64 / n as f64 - 0.09).abs() < 0.01);
		assert!((revolvers as f64 / n as f64 - 0.28).abs() < 0.01);
	}

	#[test]
	fn a_gun_storage_list_loads_the_gun_full_and_brings_spare_magazines_and_no_loose_rounds() {
		let flags = ListFlags {
			gun_storage: true,
			..ListFlags::default()
		};
		let mut rng = rng();
		let state = gun_at_spawn(pistol(), Wear::Plain, flags, &mut rng);
		assert_eq!(
			state,
			GunState {
				rounds: 15,
				magazine_inserted: true
			}
		);
		let spares: Vec<_> = (0..10_000)
			.map(|_| spares_at_spawn(pistol(), 15, Wear::Plain, flags, &mut rng))
			.collect();
		assert!(spares.iter().all(|s| s.loose_items == 0 && !s.magazines.is_empty()));
		let mean = spares.iter().map(|s| s.magazines.len()).sum::<usize>() as f64 / 10_000.0;
		assert!((mean - 1.28).abs() < 0.03, "{mean}");
	}

	#[test]
	fn a_no_ammunition_list_and_a_trash_list_bring_nothing() {
		let none = ListFlags {
			no_ammunition: true,
			..ListFlags::default()
		};
		let mut rng = rng();
		assert_eq!(gun_at_spawn(pistol(), Wear::Plain, none, &mut rng), GunState::default());
		assert_eq!(
			spares_at_spawn(pistol(), 15, Wear::Plain, none, &mut rng),
			SpareAmmunition::default()
		);
		assert_eq!(
			spares_at_spawn(pistol(), 15, Wear::Trash, ListFlags::default(), &mut rng),
			SpareAmmunition::default()
		);
	}

	#[test]
	fn a_plain_list_brings_a_box_about_half_the_time_for_a_magazine_gun() {
		let mut rng = rng();
		let n = 20_000;
		let boxes: u32 = (0..n)
			.map(|_| {
				spares_at_spawn(pistol(), 15, Wear::Plain, ListFlags::default(), &mut rng).boxes
			})
			.sum();
		assert!((f64::from(boxes) / f64::from(n) - 0.485).abs() < 0.02);
	}
}
