//! Combat rules of a character: the configuration, the critical chance of a swing, the jam chance of a firearm and the
//! damage a melee hit relays to a zombie (spec `sim/movement-combat.md`, C1 to C3, F1 to F3).
//!
//! Plain functions over numbers: the simulation reads the attacker's skills, moodle levels and weapon and passes them
//! in. Rules that the original reads from the live combat configuration take the [`CombatConfig`] as an argument.

pub mod attack_kind;
pub mod close_kill;
pub mod config;
pub mod critical;
pub mod hit_events;
pub mod hit_list;
pub mod hit_noise;
pub mod hit_on_zombie;
pub mod jam;
pub mod maintenance_xp;
pub mod melee_damage;
pub mod object_blows;
pub mod object_tries;
pub mod shove;
pub mod stomp_foot;
pub mod swing_costs;
pub mod swing_roll;
pub mod swing_speed;
pub mod weapon_skills;
pub mod zombie_armour;
pub mod zombie_wound;

pub use config::{CombatConfig, CombatKey};
