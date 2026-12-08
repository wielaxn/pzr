//! What one hit does to a zombie: the damage applied, the health it takes, the force and the stagger it gives, and which part was
//! hit (spec `sim/combat-hit.md` H1 to H6 and H8).
//!
//! The rules are plain functions of the numbers the caller reads: the weapon, the attacker's weapon level and Strength, the zombie's
//! facing and its count of recent hits. No random draw is inside a hit except the part, which has its own function.

/// H1: a zombie takes half as much again as a player would.
const NON_PLAYER_FACTOR: f32 = 1.5;
/// H1: and half as much again when it does not face the attacker.
const NOT_FACING_FACTOR: f32 = 1.5;
/// H1: a two-handed weapon held in one hand does half.
const ONE_HAND_FACTOR: f32 = 0.5;
/// H1: the damage factor at weapon level 0, and what each level adds.
const WEAPON_FACTOR_AT_ZERO: f32 = 0.3;
const WEAPON_FACTOR_PER_LEVEL: f32 = 0.1;
/// H1: from this many recent hits on, each melee hit does more than the one before.
const ESCALATION_FROM_HITS: u32 = 3;
const ESCALATION_PER_HIT: f32 = 1.5;
/// H1: the zombie faces the attacker when the cosine between its (compass-rounded) forward direction and the direction to the attacker
/// is above this (72 degrees faces, 73 does not).
const FACING_COSINE_ABOVE: f64 = 0.3;
/// H1: the compass has eight directions, 45 degrees apart.
const COMPASS_STEP_DEGREES: f64 = 45.0;
/// H3: the share of the damage applied that a melee hit takes from the health; firearms and thrown weapons take all of it.
const MELEE_HEALTH_PER_DAMAGE: f32 = 0.15;
const RANGED_HEALTH_PER_DAMAGE: f32 = 1.0;
/// H5: the hit force is `(1.5 + 0.1 Strength) D M E`, at most 2; an ignore-damage hit divides by 5.4 and is held to 1.
const FORCE_BASE: f32 = 1.5;
const FORCE_PER_STRENGTH: f32 = 0.1;
const FORCE_CAP: f32 = 2.0;
const IGNORE_DAMAGE_FORCE_DIVISOR: f32 = 5.4;
const IGNORE_DAMAGE_FORCE_CAP: f32 = 1.0;
/// H5: the attacker's hitting modifier is 0.75 at Strength 0 and rises 0.05 a level.
const HITTING_MOD_AT_ZERO: f32 = 0.75;
const HITTING_MOD_PER_LEVEL: f32 = 0.05;
/// H5: an axe at this weapon level or more doubles the stagger.
const AXE_DOUBLE_STAGGER_FROM_LEVEL: u8 = 6;
const AXE_STAGGER_FACTOR: f32 = 2.0;
/// H6: where a hit lands: the shares of the head and the upper torso; the rest is the lower torso.
const HEAD_SHARE: f64 = 0.1404;
const UPPER_TORSO_SHARE: f64 = 0.4353;

/// How the weapon reaches the zombie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitKind {
	Melee,
	/// A firearm: it takes all the damage from the health and adds nothing to the hit counter.
	Ranged,
	/// A grenade, trap or bomb: the damage is the number as given.
	Thrown,
}

/// What the rules read of the weapon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitWeapon {
	pub kind: HitKind,
	pub two_handed: bool,
	/// The script's push-back value.
	pub push_back: f32,
	/// The weapon is of the Small Blade category (it never staggers).
	pub small_blade: bool,
	/// The weapon is of the Axe category (a high weapon level doubles its stagger).
	pub axe: bool,
}

/// One hit, as the caller reports it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZombieHit {
	pub weapon: HitWeapon,
	/// The weapon level the attacker reads for the weapon (0 for a ranged or uncategorised weapon).
	pub weapon_level: u8,
	pub strength_level: u8,
	/// The damage number the swing or shot rolled.
	pub damage_number: f32,
	/// The scale the caller chose.
	pub delta: f32,
	/// What a critical swing and a swing at the floor multiply the damage applied by (weapon-melee WM9); 1 for every other hit.
	pub damage_multiplier: f32,
	pub held_in_both_hands: bool,
	pub zombie_faces_attacker: bool,
	/// The zombie's count of recent hits before this one.
	pub recent_hits: u32,
	/// The hit is a report that the server only applies.
	pub remote: bool,
	pub ignore_damage: bool,
}

/// What the hit did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitResult {
	pub damage_applied: f32,
	/// How much the zombie's health falls (0 for an ignore-damage hit).
	pub health_loss: f32,
	pub hit_force: f32,
	pub stagger_time_mod: f32,
	/// Whether the hit adds one to the zombie's counter of recent hits.
	pub adds_recent_hit: bool,
	/// Whether the zombie is put in the stagger-back state (every hit that is not a remote one).
	pub staggers_back: bool,
}

/// The part of a zombie a hit lands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZombieHitPart {
	Head,
	UpperTorso,
	LowerTorso,
}

/// H5: the attacker's hitting modifier.
pub fn hitting_mod(strength_level: u8) -> f32 {
	HITTING_MOD_AT_ZERO + HITTING_MOD_PER_LEVEL * f32::from(strength_level)
}

/// H1: whether a zombie that faces `facing_degrees` faces an attacker who stands in `direction_to_attacker_degrees` from it. Both are
/// angles of the direction in the plane of the squares; the zombie's forward direction is first rounded to the nearest of eight compass
/// directions.
pub fn zombie_faces_attacker(
	facing_degrees: f64,
	direction_to_attacker_degrees: f64,
) -> bool {
	let compass = (facing_degrees / COMPASS_STEP_DEGREES).round() * COMPASS_STEP_DEGREES;
	let difference = (compass - direction_to_attacker_degrees).to_radians();
	difference.cos() > FACING_COSINE_ABOVE
}

/// H1 to H5, H8: what one hit does to a zombie.
pub fn hit_zombie(hit: &ZombieHit) -> HitResult {
	let kind = hit.weapon.kind;
	let scaled = hit.damage_number * hit.delta;
	let escalation = recent_hit_escalation(kind, hit.recent_hits);
	let (damage_applied, hit_force) = match kind {
		HitKind::Thrown => (scaled, 0.0),
		_ if hit.remote => (hit.damage_number, 0.0),
		_ => (
			scaled * melee_factor(hit) * escalation * swing_multiplier(hit),
			force(hit, scaled, escalation),
		),
	};
	HitResult {
		damage_applied,
		health_loss: if hit.ignore_damage {
			0.0
		} else {
			damage_applied * health_per_damage(kind)
		},
		hit_force,
		stagger_time_mod: stagger_time_mod(hit),
		adds_recent_hit: kind == HitKind::Melee && !hit.ignore_damage,
		staggers_back: !hit.remote,
	}
}

/// H1: the weapon level, non-player, facing and hand terms.
fn melee_factor(hit: &ZombieHit) -> f32 {
	let level = WEAPON_FACTOR_AT_ZERO + WEAPON_FACTOR_PER_LEVEL * f32::from(hit.weapon_level);
	let mut factor = level * NON_PLAYER_FACTOR;
	if !hit.zombie_faces_attacker {
		factor *= NOT_FACING_FACTOR;
	}
	if hit.weapon.two_handed && !hit.held_in_both_hands {
		factor *= ONE_HAND_FACTOR;
	}
	factor
}

/// WM9: the multiplier of a critical swing or a swing at the floor; it does not apply to a hit whose damage is ignored.
fn swing_multiplier(hit: &ZombieHit) -> f32 {
	if hit.ignore_damage {
		1.0
	} else {
		hit.damage_multiplier
	}
}

/// H1: a melee hit on a zombie hit three or more times recently does 1.5 times the count less one; every other hit does 1.
fn recent_hit_escalation(
	kind: HitKind,
	recent_hits: u32,
) -> f32 {
	if kind == HitKind::Melee && recent_hits >= ESCALATION_FROM_HITS {
		ESCALATION_PER_HIT * (recent_hits - 1) as f32
	} else {
		1.0
	}
}

fn force(
	hit: &ZombieHit,
	scaled: f32,
	escalation: f32,
) -> f32 {
	let per_damage = FORCE_BASE + FORCE_PER_STRENGTH * f32::from(hit.strength_level);
	if hit.ignore_damage {
		(per_damage * scaled / IGNORE_DAMAGE_FORCE_DIVISOR).min(IGNORE_DAMAGE_FORCE_CAP)
	} else {
		(per_damage * scaled * escalation).min(FORCE_CAP)
	}
}

fn health_per_damage(kind: HitKind) -> f32 {
	match kind {
		HitKind::Melee => MELEE_HEALTH_PER_DAMAGE,
		HitKind::Ranged | HitKind::Thrown => RANGED_HEALTH_PER_DAMAGE,
	}
}

/// H5: the push-back value times the hitting modifier; a small blade gives none and a high-level axe twice.
fn stagger_time_mod(hit: &ZombieHit) -> f32 {
	if hit.weapon.small_blade {
		return 0.0;
	}
	let time = hit.weapon.push_back * hitting_mod(hit.strength_level);
	if hit.weapon.axe && hit.weapon_level >= AXE_DOUBLE_STAGGER_FROM_LEVEL {
		time * AXE_STAGGER_FACTOR
	} else {
		time
	}
}

/// H3: the health after a hit takes `loss`, cut at 0.
pub fn health_after(
	health: f32,
	loss: f32,
) -> f32 {
	(health - loss).max(0.0)
}

/// H6: the part a hit lands on, from a draw in `[0, 1)`: the head, the upper torso or the lower torso, never elsewhere.
pub fn pick_hit_part(draw: f64) -> ZombieHitPart {
	if draw < HEAD_SHARE {
		ZombieHitPart::Head
	} else if draw < HEAD_SHARE + UPPER_TORSO_SHARE {
		ZombieHitPart::UpperTorso
	} else {
		ZombieHitPart::LowerTorso
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn bat() -> HitWeapon {
		HitWeapon {
			kind: HitKind::Melee,
			two_handed: true,
			push_back: 0.5,
			small_blade: false,
			axe: false,
		}
	}

	fn swing() -> ZombieHit {
		ZombieHit {
			weapon: bat(),
			weapon_level: 0,
			strength_level: 0,
			damage_number: 1.0,
			delta: 1.0,
			damage_multiplier: 1.0,
			held_in_both_hands: true,
			zombie_faces_attacker: true,
			recent_hits: 0,
			remote: false,
			ignore_damage: false,
		}
	}

	fn damage(hit: ZombieHit) -> f32 {
		hit_zombie(&hit).damage_applied
	}

	// spec H1, examples: bat in both hands at skill 0, facing: 0.45; from behind 0.675; one hand 0.225; level 5: 1.2.
	#[test]
	fn the_examples_of_the_spec_come_out() {
		assert!((damage(swing()) - 0.45).abs() < 1e-6);
		let behind = ZombieHit {
			zombie_faces_attacker: false,
			..swing()
		};
		assert!((damage(behind) - 0.675).abs() < 1e-6);
		let one_hand = ZombieHit {
			held_in_both_hands: false,
			..swing()
		};
		assert!((damage(one_hand) - 0.225).abs() < 1e-6);
		let skilled = ZombieHit {
			weapon_level: 5,
			..swing()
		};
		assert!((damage(skilled) - 1.2).abs() < 1e-6);
	}

	// spec H1: E is 1 for 0 to 2 recent hits and 1.5 (n - 1) from 3: 3, 4.5, 6.
	#[test]
	fn recent_hits_escalate_from_the_third() {
		let factor = |recent_hits| {
			damage(ZombieHit {
				recent_hits,
				..swing()
			}) / 0.45
		};
		for (recent_hits, expected) in [(0, 1.0), (2, 1.0), (3, 3.0), (4, 4.5), (5, 6.0)] {
			assert!((factor(recent_hits) - expected).abs() < 1e-5, "{recent_hits}");
		}
	}

	// spec H2: a remote hit applies the damage number as given, with no force, and does not stagger.
	#[test]
	fn a_remote_hit_applies_the_number_as_given() {
		let result = hit_zombie(&ZombieHit {
			remote: true,
			damage_number: 2.0,
			delta: 5.0,
			..swing()
		});
		assert_eq!((result.damage_applied, result.hit_force), (2.0, 0.0));
		assert!(!result.staggers_back && result.adds_recent_hit);
	}

	// spec H3: a melee hit takes 0.15 of the damage from the health, a firearm all of it, an ignore-damage hit nothing.
	#[test]
	fn health_falls_by_the_share_of_the_weapon_kind() {
		assert!((hit_zombie(&swing()).health_loss - 0.0675).abs() < 1e-6);
		let shot = ZombieHit {
			weapon: HitWeapon {
				kind: HitKind::Ranged,
				..bat()
			},
			..swing()
		};
		assert!((hit_zombie(&shot).health_loss - 0.45).abs() < 1e-6);
		assert!(!hit_zombie(&shot).adds_recent_hit);
		let harmless = ZombieHit {
			ignore_damage: true,
			..swing()
		};
		assert_eq!(hit_zombie(&harmless).health_loss, 0.0);
		assert!(!hit_zombie(&harmless).adds_recent_hit);
	}

	// spec H5: stagger is push-back times the hitting modifier; a small blade gives none, an axe of level 6 doubles it.
	#[test]
	fn stagger_follows_the_weapon_and_the_attacker() {
		assert!((hit_zombie(&swing()).stagger_time_mod - 0.375).abs() < 1e-6);
		let strong = ZombieHit {
			strength_level: 10,
			..swing()
		};
		assert!((hit_zombie(&strong).stagger_time_mod - 0.625).abs() < 1e-6);
		let knife = ZombieHit {
			weapon: HitWeapon {
				small_blade: true,
				..bat()
			},
			..swing()
		};
		assert_eq!(hit_zombie(&knife).stagger_time_mod, 0.0);
		let axe = |weapon_level| ZombieHit {
			weapon: HitWeapon {
				axe: true,
				push_back: 0.3,
				..bat()
			},
			weapon_level,
			..swing()
		};
		let (low, high) = (hit_zombie(&axe(5)), hit_zombie(&axe(6)));
		assert!((high.stagger_time_mod / low.stagger_time_mod - 2.0).abs() < 1e-5);
	}

	// spec H1: 72 degrees off still faces, 73 does not; the forward direction is rounded to the compass first.
	#[test]
	fn facing_is_the_cosine_of_the_compass_direction() {
		assert!(zombie_faces_attacker(0.0, 72.0));
		assert!(!zombie_faces_attacker(0.0, 73.0));
		assert!(zombie_faces_attacker(40.0, 0.0));
		assert!(!zombie_faces_attacker(0.0, 90.0));
		assert!(!zombie_faces_attacker(0.0, 180.0));
	}

	// WM9: a critical swing or a swing at the floor multiplies the damage applied and the health it takes, not the force; a hit whose damage is ignored keeps its own.
	#[test]
	fn the_multiplier_of_a_critical_swing_scales_the_damage_and_the_health_loss() {
		let plain = hit_zombie(&swing());
		let critical = hit_zombie(&ZombieHit {
			damage_multiplier: 5.0,
			..swing()
		});
		assert!((critical.damage_applied / plain.damage_applied - 5.0).abs() < 1e-5);
		assert!((critical.health_loss / plain.health_loss - 5.0).abs() < 1e-5);
		assert_eq!(critical.hit_force, plain.hit_force);
		let harmless = hit_zombie(&ZombieHit {
			damage_multiplier: 5.0,
			ignore_damage: true,
			..swing()
		});
		assert!((harmless.damage_applied - plain.damage_applied).abs() < 1e-6);
	}

	#[test]
	fn the_part_is_the_head_the_upper_or_the_lower_torso() {
		assert_eq!(pick_hit_part(0.0), ZombieHitPart::Head);
		assert_eq!(pick_hit_part(0.3), ZombieHitPart::UpperTorso);
		assert_eq!(pick_hit_part(0.9), ZombieHitPart::LowerTorso);
	}

	// spec H3: a health of 0.0675 against a damage of 0.45 is dead; 0.07 is left with 0.0025.
	#[test]
	fn health_is_cut_at_zero() {
		assert_eq!(health_after(0.0675, 0.0675), 0.0);
		assert!((health_after(0.07, 0.0675) - 0.0025).abs() < 1e-6);
		assert_eq!(health_after(0.01, 0.5), 0.0);
	}
}
