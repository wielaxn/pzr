//! What the local player's attack tells the Lua of this update (spec player-combat PA16, PA25; weapon-melee WM4, WM16, WM18, WM19).

use pz_entities::hecs::Entity;

use crate::logic::combat::hit_on_zombie::ZombieHitPart;

/// One thing that happened in the player's attack. `bare_hands` says the weapon the events carry is the bare-hands weapon (a shove or a stomp), whatever
/// the hands hold.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AttackReport {
	/// The press was accepted and the attack state began: `OnWeaponSwing`.
	Started {
		player: Entity,
		bare_hands: bool,
	},
	/// The swing's animation reached its collision-check moment: `OnWeaponSwingHitPoint`, and the last hit count is set to the size of the hit list.
	HitPoint {
		player: Entity,
		hit_count: usize,
		bare_hands: bool,
	},
	/// A zombie of the hit list is about to take the hit, before any damage: `OnHitZombie` with the part the event names.
	ZombieHit {
		player: Entity,
		zombie: Entity,
		part: ZombieHitPart,
		bare_hands: bool,
	},
	/// A character of the hit list takes the hit: `OnWeaponHitCharacter` and `OnPlayerGetDamage`, both with `damage`.
	CharacterHit {
		player: Entity,
		target: Entity,
		damage: f32,
		bare_hands: bool,
	},
	/// What the hit did, known when the swing makes it: `OnZombieDead` when it `killed` the target, the Strength the hit trains when it left the target alive,
	/// `OnWeaponHitXp` when `experience` is set, and the Maintenance experience (the amount before the boost) the weapon check earned. `damage_number` is the
	/// roll before the critical, floor and hit-counter factors.
	Struck {
		player: Entity,
		target: Entity,
		damage_number: f32,
		killed: bool,
		trains_strength: bool,
		experience: bool,
		maintenance: Option<f32>,
		bare_hands: bool,
	},
	/// The swing struck an object of the world, before the damage: `OnWeaponHitThumpable` with the weapon and the object (a door, a window, a barricade, a built
	/// object or a compost bin; not a tree), in the order the objects were found (weapon-melee WM12).
	ObjectStruck {
		player: Entity,
		object: StruckObject,
	},
	/// Every object the swing struck was a tree (a swing at a zombie and a tree counts): `OnWeaponHitTree`, which the shipped handler answers with Strength
	/// experience (weapon-melee WM13).
	TreesStruck {
		player: Entity,
	},
	/// The attack animation ended: `OnPlayerAttackFinished` (measured for a swing at nothing too).
	Finished {
		player: Entity,
		bare_hands: bool,
	},
}

/// An object of the world a swing struck.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StruckObject {
	/// An object of the map: its square and its place in the square's list.
	Map {
		x: i32,
		y: i32,
		level: i32,
		index: usize,
	},
	/// A built object or a compost bin, which is an entity of its own.
	Built(Entity),
}

/// The reports of this update, in the order they happened: one target's whole sequence before the next target's. The animation plugin adds them; the Lua host fires the events, and the animation
/// plugin empties the list at the start of the next update.
#[derive(Debug, Default)]
pub struct AttackReports(pub Vec<AttackReport>);
