//! The armour a zombie's clothes give it against a melee hit: the garments with their defense at each part, the holes a zombie gets when it is made, and the
//! factor a hit's damage number is multiplied by (spec `sim/weapon-melee.md` WM8, WM8a; `sim/clothing.md` D1 to D5; `sim/sandbox-effects.md` SB-Z13).
//!
//! Plain functions over numbers: the simulation hands in the garments' covers and the draws.

use std::sync::Arc;

use pz_core::rng::WorldRng;
use pz_items::clothing_cover::{COVER_PART_COUNT, ClothingCover, DefenseKind};

/// WM8: a hit draws its part uniformly from the first ten parts of the body (hands, forearms, upper arms, upper and lower torso, head, neck).
pub const HIT_PART_COUNT: usize = 10;
/// D3: the scratch defense and the bite defense of the layers over a part are each cut at this before they are combined.
const KIND_DEFENSE_CUT: f32 = 100.0;
/// WM8: the scratch defense counts by half and the bite defense whole.
const SCRATCH_SHARE: f32 = 0.5;
/// SB-Z13: the stock `ZombiesArmorFactor`.
const STOCK_ARMOUR_FACTOR: f32 = 2.0;
/// SB-Z13: the stock `ZombiesMaxDefense`.
const STOCK_MAX_DEFENSE: f32 = 85.0;
/// SB-Z13: no sandbox maximum goes above a full defense.
const FULL_DEFENSE: f32 = 100.0;

/// WM8a: the tries of each of the two loops, and the one-in chance of each try, for a world younger than a month at the stock `ClothingDegradation`.
const NEW_WORLD_TRIES_PER_LOOP: u32 = 8;
const NEW_WORLD_TRY_ONE_IN: u64 = 4;
/// WM8a: the two loops the tries are made in.
const HOLE_LOOPS: u32 = 2;

/// The sandbox values of the zombie armour (SB-Z13): the factor the combined defense is multiplied by and the greatest defense a part can have.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmourRules {
	/// `ZombiesArmorFactor`.
	pub factor: f32,
	/// `ZombiesMaxDefense`, in percent.
	pub max_defense: f32,
}

impl ArmourRules {
	/// The stock values: factor 2 and a greatest defense of 85.
	pub const STOCK: ArmourRules = ArmourRules {
		factor: STOCK_ARMOUR_FACTOR,
		max_defense: STOCK_MAX_DEFENSE,
	};
}

/// One garment as the armour reads it: where it covers, how much it defends there, and where it has holes (D1, D2, D5).
#[derive(Debug, Clone, PartialEq)]
pub struct ArmourLayer {
	covers: [bool; COVER_PART_COUNT],
	scratch: [f32; COVER_PART_COUNT],
	bite: [f32; COVER_PART_COUNT],
	holes: [bool; COVER_PART_COUNT],
	can_have_holes: bool,
}

impl ArmourLayer {
	/// The layer a garment's script makes, with no hole.
	pub fn of(cover: &ClothingCover) -> ArmourLayer {
		let mut layer = ArmourLayer {
			covers: [false; COVER_PART_COUNT],
			scratch: [0.0; COVER_PART_COUNT],
			bite: [0.0; COVER_PART_COUNT],
			holes: [false; COVER_PART_COUNT],
			can_have_holes: cover.can_have_holes(),
		};
		for part in 0..COVER_PART_COUNT {
			layer.scratch[part] = cover.defense_at(DefenseKind::Scratch, part);
			layer.bite[part] = cover.defense_at(DefenseKind::Bite, part);
		}
		for &part in cover.covered_parts() {
			layer.covers[part] = true;
		}
		layer
	}

	/// A garment that covers nothing (an item the scripts have no cover for).
	pub fn bare() -> ArmourLayer {
		ArmourLayer {
			covers: [false; COVER_PART_COUNT],
			scratch: [0.0; COVER_PART_COUNT],
			bite: [0.0; COVER_PART_COUNT],
			holes: [false; COVER_PART_COUNT],
			can_have_holes: true,
		}
	}

	/// Whether the garment covers the part and has no hole there: the layers that defend.
	fn defends(
		&self,
		part: usize,
	) -> bool {
		self.covers[part] && !self.holes[part]
	}

	/// A hole at the part (D5): the garment stops defending there. A garment that cannot have holes takes none.
	fn tear(
		&mut self,
		part: usize,
	) {
		if self.can_have_holes {
			self.holes[part] = true;
		}
	}
}

/// The garments a zombie wears, in the order they were put on (the last is the outermost), with their holes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Armour {
	layers: Arc<[ArmourLayer]>,
}

impl Armour {
	/// The armour of garments with no hole.
	pub fn of_layers(layers: Vec<ArmourLayer>) -> Armour {
		Armour {
			layers: layers.into(),
		}
	}

	/// The armour of the same garments after the holes a zombie gets when it is made (WM8a).
	pub fn with_creation_holes(
		&self,
		tries: CreationHoles,
		rng: &mut WorldRng,
	) -> Armour {
		let mut layers = self.layers.to_vec();
		make_creation_holes(&mut layers, tries, rng);
		Armour::of_layers(layers)
	}

	/// How many garments there are.
	pub fn garment_count(&self) -> usize {
		self.layers.len()
	}

	/// How many holes the garments have in all.
	pub fn hole_count(&self) -> usize {
		self.layers.iter().map(|layer| layer.holes.iter().filter(|&&hole| hole).count()).sum()
	}

	/// WM8: the factor a hit at the part multiplies its damage by: one minus the combined defense, which is the scratch and bite defense of the layers over the
	/// part (each cut at 100), the scratch counting half, times the sandbox factor and held at the sandbox maximum.
	pub fn factor_at(
		&self,
		part: usize,
		rules: &ArmourRules,
	) -> f32 {
		let (scratch, bite) = self
			.layers
			.iter()
			.filter(|layer| layer.defends(part))
			.fold((0.0, 0.0), |(scratch, bite), layer| {
				(scratch + layer.scratch[part], bite + layer.bite[part])
			});
		let combined = SCRATCH_SHARE * scratch.min(KIND_DEFENSE_CUT) + bite.min(KIND_DEFENSE_CUT);
		let defense = (combined * rules.factor).min(rules.max_defense.min(FULL_DEFENSE));
		(1.0 - defense / FULL_DEFENSE).abs()
	}

	/// WM8: the factor of a hit whose part is drawn uniformly from the ten parts a standing target is hit at.
	pub fn factor_of_hit(
		&self,
		draw: f64,
		rules: &ArmourRules,
	) -> f32 {
		let part = ((draw * HIT_PART_COUNT as f64) as usize).min(HIT_PART_COUNT - 1);
		self.factor_at(part, rules)
	}
}

/// WM8a: how many tries a zombie's clothes get when it is made, in two loops, and the chance of each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreationHoles {
	pub tries_per_loop: u32,
	/// Each try happens with chance one in this.
	pub try_one_in: u64,
}

impl CreationHoles {
	/// A world younger than a month at the stock `ClothingDegradation`: two loops of 8 tries, each with chance 1 in 4.
	// pzr:dev D1586 a zombie's creation holes are always those of a world younger than a month: the tries and their chance by the world's age and the option are source only
	pub const NEW_WORLD: CreationHoles = CreationHoles {
		tries_per_loop: NEW_WORLD_TRIES_PER_LOOP,
		try_one_in: NEW_WORLD_TRY_ONE_IN,
	};
}

/// WM8a: each try that happens draws a part from all 18 and puts a hole in the outermost garment that covers it and has none there.
fn make_creation_holes(
	layers: &mut [ArmourLayer],
	tries: CreationHoles,
	rng: &mut WorldRng,
) {
	for _ in 0..HOLE_LOOPS * tries.tries_per_loop {
		if rng.below(tries.try_one_in) != 0 {
			continue;
		}
		let part = rng.below(COVER_PART_COUNT as u64) as usize;
		if let Some(outermost) = layers.iter_mut().rev().find(|layer| layer.defends(part)) {
			outermost.tear(part);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A garment covering the given parts with the same scratch and bite defense at each.
	fn garment(
		parts: &[usize],
		scratch: f32,
		bite: f32,
	) -> ArmourLayer {
		let mut layer = ArmourLayer {
			covers: [false; COVER_PART_COUNT],
			scratch: [0.0; COVER_PART_COUNT],
			bite: [0.0; COVER_PART_COUNT],
			holes: [false; COVER_PART_COUNT],
			can_have_holes: true,
		};
		for &part in parts {
			layer.covers[part] = true;
			layer.scratch[part] = scratch;
			layer.bite[part] = bite;
		}
		layer
	}

	const HAND: usize = 0;
	const TORSO: usize = 6;
	const HEAD: usize = 8;
	const TORSO_AND_ARMS: [usize; 5] = [2, 3, 4, 5, TORSO];

	fn jacket_over_jumper() -> Armour {
		Armour::of_layers(vec![
			garment(&TORSO_AND_ARMS, 10.0, 0.0),
			garment(&TORSO_AND_ARMS, 25.0, 10.0),
		])
	}

	// weapon.melee.roll.armour.001, WM8: a jacket (25 and 10) over a jumper (10 and 0) gives 2 x (0.5 x 35 + 10) = 55, so a factor of 0.45.
	#[test]
	fn a_jacket_over_a_jumper_lets_forty_five_hundredths_through() {
		let factor = jacket_over_jumper().factor_at(TORSO, &ArmourRules::STOCK);
		assert!((factor - 0.45).abs() < 1e-6, "{factor}");
	}

	// WM8: a jumper alone (scratch 10): 2 x 0.5 x 10 = 10 percent, a factor of 0.9; hands and head, which it does not cover, take the whole.
	#[test]
	fn a_jumper_alone_lets_nine_tenths_through_and_leaves_hands_and_head_bare() {
		let armour = Armour::of_layers(vec![garment(&TORSO_AND_ARMS, 10.0, 0.0)]);
		assert!((armour.factor_at(TORSO, &ArmourRules::STOCK) - 0.9).abs() < 1e-6);
		assert_eq!(armour.factor_at(HAND, &ArmourRules::STOCK), 1.0);
		assert_eq!(armour.factor_at(HEAD, &ArmourRules::STOCK), 1.0);
	}

	// WM8a, D5: a hole in the jacket at the torso takes the jacket's defense there, so the jumper alone counts: 0.9; the arms still have the jacket.
	#[test]
	fn a_hole_in_the_jacket_leaves_the_jumper_under_it() {
		let mut layers =
			vec![garment(&TORSO_AND_ARMS, 10.0, 0.0), garment(&TORSO_AND_ARMS, 25.0, 10.0)];
		layers[1].tear(TORSO);
		let armour = Armour::of_layers(layers);
		assert!((armour.factor_at(TORSO, &ArmourRules::STOCK) - 0.9).abs() < 1e-6);
		assert!((armour.factor_at(2, &ArmourRules::STOCK) - 0.45).abs() < 1e-6);
	}

	// D3, WM8: each kind is cut at 100, and the combined defense at the sandbox maximum of 85, so a part never lets less than 0.15 through.
	#[test]
	fn the_layers_add_and_the_defense_stops_at_the_sandbox_maximum() {
		let armour =
			Armour::of_layers(vec![garment(&[TORSO], 80.0, 30.0), garment(&[TORSO], 80.0, 30.0)]);
		assert!((armour.factor_at(TORSO, &ArmourRules::STOCK) - 0.15).abs() < 1e-6);
		let no_cap = ArmourRules {
			factor: 2.0,
			max_defense: 100.0,
		};
		assert_eq!(armour.factor_at(TORSO, &no_cap), 0.0);
		let one_for_one = ArmourRules {
			factor: 1.0,
			max_defense: 85.0,
		};
		let jumper = Armour::of_layers(vec![garment(&[TORSO], 10.0, 0.0)]);
		assert!((jumper.factor_at(TORSO, &one_for_one) - 0.95).abs() < 1e-6);
	}

	// WM8: a garment that cannot have holes absorbs a try without a hole.
	#[test]
	fn a_garment_that_cannot_have_holes_takes_the_try_and_keeps_its_defense() {
		let mut layer = garment(&[TORSO], 10.0, 0.0);
		layer.can_have_holes = false;
		let mut layers = vec![layer];
		let mut rng = WorldRng::from_seed(1);
		make_creation_holes(
			&mut layers,
			CreationHoles {
				tries_per_loop: 50,
				try_one_in: 1,
			},
			&mut rng,
		);
		assert!(!layers[0].holes[TORSO]);
	}

	// WM8a: the hole goes to the outermost garment that covers the part and has none there; the next try at that part goes to the one under it.
	#[test]
	fn a_hole_goes_to_the_outermost_garment_that_has_none_there() {
		let mut layers = vec![garment(&[TORSO], 10.0, 0.0), garment(&[TORSO], 25.0, 10.0)];
		layers[1].tear(TORSO);
		let mut rng = WorldRng::from_seed(3);
		// every try happens and the torso is one of 18 parts: enough tries reach it
		make_creation_holes(
			&mut layers,
			CreationHoles {
				tries_per_loop: 200,
				try_one_in: 1,
			},
			&mut rng,
		);
		assert!(layers[0].holes[TORSO] && layers[1].holes[TORSO]);
	}

	// WM8: the part of a hit is drawn uniformly from ten.
	#[test]
	fn the_ten_parts_of_a_hit_are_the_ten_tenths_of_the_draw() {
		let armour = jacket_over_jumper();
		let rules = ArmourRules::STOCK;
		assert_eq!(armour.factor_of_hit(0.05, &rules), armour.factor_at(0, &rules));
		assert_eq!(armour.factor_of_hit(0.65, &rules), armour.factor_at(6, &rules));
		assert_eq!(armour.factor_of_hit(0.999_999, &rules), armour.factor_at(9, &rules));
	}
}
