//! The kind of a melee press: which of the weapon's swings the animation plays (spec weapon-melee WM1, player-combat PA2). The kind is the value of the
//! variable the attack nodes choose by.

use pz_core::WorldRng;

/// The swings a press can choose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackKind {
	Default,
	Overhead,
	Uppercut,
	/// The swing at nothing: the hit list was empty and the target is not on the floor.
	Miss,
	/// A spear thrust at a target behind glass.
	SpearStab,
}

impl AttackKind {
	/// The text of the variable the nodes' conditions read.
	pub fn variable_text(self) -> &'static str {
		match self {
			AttackKind::Default => "default",
			AttackKind::Overhead => "overhead",
			AttackKind::Uppercut => "uppercut",
			AttackKind::Miss => "miss",
			AttackKind::SpearStab => "spearStab",
		}
	}
}

/// The weapon types that swing, by the text of the `Weapon` variable. A weapon of any other type (a gun, a thrown item, nothing) has no attack kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwingFamily {
	OneHanded,
	TwoHanded,
	Knife,
	Heavy,
	Spear,
	Chainsaw,
}

impl SwingFamily {
	/// The family of a `Weapon` variable text, when it is one that swings.
	pub fn of_weapon_type(weapon: &str) -> Option<SwingFamily> {
		match weapon {
			"1handed" => Some(SwingFamily::OneHanded),
			"2handed" => Some(SwingFamily::TwoHanded),
			"knife" => Some(SwingFamily::Knife),
			"heavy" => Some(SwingFamily::Heavy),
			"spear" => Some(SwingFamily::Spear),
			"chainsaw" => Some(SwingFamily::Chainsaw),
			_ => None,
		}
	}

	/// WM1: the weights of the kinds the family draws from, in the order default, overhead, uppercut.
	fn weights(self) -> [u64; 3] {
		match self {
			SwingFamily::OneHanded | SwingFamily::TwoHanded | SwingFamily::Knife => [20, 10, 10],
			SwingFamily::Heavy => [20, 10, 0],
			SwingFamily::Spear | SwingFamily::Chainsaw => [20, 0, 0],
		}
	}
}

/// A spear's target farther than this makes the thrust an overhead strike when nothing else stands near it (PA2).
const SPEAR_FAR_TARGET: f32 = 1.25;

/// What the press knows about the targets (the hit list of PA12, which is built elsewhere).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PressTargets {
	/// The hit list of the press has someone in it.
	pub any_hit: bool,
	/// The best target lies on the floor: the swing is the floor swing and cannot miss.
	pub on_floor: bool,
	/// The distance to the nearest target, in tiles.
	pub nearest_distance: Option<f32>,
	/// Another zombie stands within 1.7 tiles of the nearest target (it keeps the spear's plain thrust).
	pub crowded: bool,
	/// The first target is behind a transparent wall.
	pub behind_glass: bool,
}

/// PA2: the kind of the press. The kind is drawn by the family's weights; with the hit list empty and the target not on the floor it becomes a miss; a
/// spear at a target behind glass thrusts, and at a far target with no one near it strikes overhead.
pub fn choose_attack_kind(
	family: SwingFamily,
	targets: &PressTargets,
	rng: &mut WorldRng,
) -> AttackKind {
	let mut kind = draw_by_weights(family.weights(), rng);
	if !targets.any_hit && !targets.on_floor {
		kind = AttackKind::Miss;
	}
	if family == SwingFamily::Spear && targets.any_hit {
		if targets.behind_glass {
			kind = AttackKind::SpearStab;
		} else if targets.nearest_distance.is_some_and(|distance| distance > SPEAR_FAR_TARGET)
			&& !targets.crowded
		{
			kind = AttackKind::Overhead;
		}
	}
	kind
}

fn draw_by_weights(
	weights: [u64; 3],
	rng: &mut WorldRng,
) -> AttackKind {
	const KINDS: [AttackKind; 3] =
		[AttackKind::Default, AttackKind::Overhead, AttackKind::Uppercut];
	let mut pick = rng.below(weights.iter().sum());
	for (kind, weight) in KINDS.into_iter().zip(weights) {
		if pick < weight {
			return kind;
		}
		pick -= weight;
	}
	AttackKind::Default
}

#[cfg(test)]
mod tests {
	use super::*;

	fn target() -> PressTargets {
		PressTargets {
			any_hit: true,
			nearest_distance: Some(0.9),
			..PressTargets::default()
		}
	}

	fn shares(
		family: SwingFamily,
		targets: PressTargets,
		draws: u32,
	) -> [u32; 5] {
		let mut rng = WorldRng::from_seed(7);
		let mut counts = [0; 5];
		for _ in 0..draws {
			match choose_attack_kind(family, &targets, &mut rng) {
				AttackKind::Default => counts[0] += 1,
				AttackKind::Overhead => counts[1] += 1,
				AttackKind::Uppercut => counts[2] += 1,
				AttackKind::Miss => counts[3] += 1,
				AttackKind::SpearStab => counts[4] += 1,
			}
		}
		counts
	}

	#[test]
	fn a_bat_draws_half_default_and_a_quarter_each_of_the_others() {
		let counts = shares(SwingFamily::TwoHanded, target(), 4000);
		assert!((1900..2100).contains(&counts[0]), "{counts:?}");
		assert!((900..1100).contains(&counts[1]) && (900..1100).contains(&counts[2]), "{counts:?}");
		assert_eq!(counts[3] + counts[4], 0);
	}

	#[test]
	fn a_heavy_weapon_never_swings_uppercut_and_a_chainsaw_only_the_default() {
		let heavy = shares(SwingFamily::Heavy, target(), 2000);
		assert_eq!(heavy[2], 0);
		assert!(heavy[0] > heavy[1]);
		let chainsaw = shares(SwingFamily::Chainsaw, target(), 500);
		assert_eq!(chainsaw[0], 500);
	}

	#[test]
	fn an_empty_hit_list_misses_unless_the_target_lies_on_the_floor() {
		let nothing = PressTargets::default();
		assert_eq!(shares(SwingFamily::Knife, nothing, 100)[3], 100);
		let floor = PressTargets {
			on_floor: true,
			..nothing
		};
		assert_eq!(shares(SwingFamily::Knife, floor, 100)[3], 0);
	}

	#[test]
	fn a_spear_strikes_overhead_at_a_far_lone_target_and_stabs_through_glass() {
		let far = PressTargets {
			nearest_distance: Some(1.3),
			..target()
		};
		assert_eq!(shares(SwingFamily::Spear, far, 100)[1], 100);
		let crowded = PressTargets {
			crowded: true,
			..far
		};
		assert_eq!(shares(SwingFamily::Spear, crowded, 100)[0], 100);
		let glass = PressTargets {
			behind_glass: true,
			..far
		};
		assert_eq!(shares(SwingFamily::Spear, glass, 100)[4], 100);
	}

	#[test]
	fn only_the_swinging_types_have_a_family() {
		assert_eq!(SwingFamily::of_weapon_type("2handed"), Some(SwingFamily::TwoHanded));
		assert_eq!(SwingFamily::of_weapon_type("handgun"), None);
		assert_eq!(SwingFamily::of_weapon_type(""), None);
	}
}
