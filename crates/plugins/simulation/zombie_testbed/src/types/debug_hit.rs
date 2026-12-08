//! A hit a tester gives a zombie by its numbers, with no weapon behind it.

use pz_actors::combat::hit_on_zombie::{HitKind, HitWeapon};
use pz_entities::hecs::Entity;
use pz_actors::HitReport;

/// The damage number of the hit when the tester gives none.
pub const DEFAULT_DAMAGE_NUMBER: f32 = 1.0;
/// The push-back of the stand-in weapon: the value of the spec's first example of a hit (`sim/combat-hit.md`: a bat in both hands).
const STAND_IN_PUSH_BACK: f32 = 0.5;

/// The numbers of a hit a tester posts: the damage number the swing would have rolled, and whether the hit knocks the zombie down.
// pzr:ext D1512 a debug call hits a zombie by its numbers (the damage number and the knock-down choice) through the fight's report queue with a stand-in melee weapon at level 0 and strength 0, so a tester sees the stagger, fall and death without a weapon; the original has no such call
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DebugHit {
	pub damage_number: f32,
	pub knocks_down: bool,
}

impl DebugHit {
	/// The report of this hit on `zombie` by `attacker` (the attacker's place decides which way the zombie is pushed and whether it faced the hit).
	pub fn report(
		self,
		zombie: Entity,
		attacker: Entity,
	) -> HitReport {
		HitReport {
			zombie,
			attacker,
			weapon: HitWeapon {
				kind: HitKind::Melee,
				two_handed: true,
				push_back: STAND_IN_PUSH_BACK,
				small_blade: false,
				axe: false,
			},
			weapon_level: 0,
			strength_level: 0,
			damage_number: self.damage_number,
			delta: 1.0,
			held_in_both_hands: true,
			remote: false,
			ignore_damage: false,
			damage_multiplier: 1.0,
			knocks_down: self.knocks_down,
		}
	}
}
