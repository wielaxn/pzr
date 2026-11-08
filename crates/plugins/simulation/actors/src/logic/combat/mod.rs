//! Combat rules of a character: the configuration, the critical chance of a swing, the jam chance of a firearm and the
//! damage a melee hit relays to a zombie (spec `sim/movement-combat.md`, C1 to C3, F1 to F3).
//!
//! Plain functions over numbers: the simulation reads the attacker's skills, moodle levels and weapon and passes them
//! in. Rules that the original reads from the live combat configuration take the [`CombatConfig`] as an argument.

pub mod config;
pub mod critical;
pub mod hit_on_zombie;
pub mod jam;
pub mod melee_damage;
pub mod weapon_skills;
pub mod zombie_wound;

pub use config::{CombatConfig, CombatKey};
