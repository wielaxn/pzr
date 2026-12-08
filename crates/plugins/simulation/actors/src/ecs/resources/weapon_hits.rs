//! The weapon hits the attackers' swings landed, waiting for the zombies to take them (spec `sim/combat-hit.md` H1 to H7, `sim/weapon-melee.md` WM9).

use pz_entities::hecs::Entity;

use crate::logic::combat::hit_on_zombie::HitWeapon;

/// A weapon hit on a zombie, as the attacker's client reports it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitReport {
	pub zombie: Entity,
	pub attacker: Entity,
	pub weapon: HitWeapon,
	/// The weapon level the attacker reads for the weapon (combat-hit W1).
	pub weapon_level: u8,
	pub strength_level: u8,
	/// The damage number the swing or shot rolled, and the scale the caller chose.
	pub damage_number: f32,
	pub delta: f32,
	/// What a critical swing and a swing at the floor multiply the damage applied by (weapon-melee WM9); 1 for every other hit.
	pub damage_multiplier: f32,
	pub held_in_both_hands: bool,
	/// The hit is a report that the server only applies.
	pub remote: bool,
	pub ignore_damage: bool,
	/// The client decided the hit knocks the zombie down (decided from the weapon's knock-down value and the zombie's state).
	pub knocks_down: bool,
}

/// The hits of the attackers' swings, in the order they happened. A swing adds its hits when its animation reaches the collision moment; the zombies take
/// them in their next stage.
#[derive(Debug, Default)]
pub struct WeaponHits(pub Vec<HitReport>);
