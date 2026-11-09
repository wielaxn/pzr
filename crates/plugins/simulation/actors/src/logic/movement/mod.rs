//! How fast a character can walk and run: the animation speed variables (spec `sim/movement-combat.md`, V1 to V12).
//!
//! A client plays a walking or running clip at a speed given by one of these variables; how far that moves the
//! character is the client's business (M1). The variables depend on the character's moodle levels, shoes, worn bags,
//! injuries, added pain, Sprinting skill and adrenaline, and are worked out by every update of the character.
//!
//! - [`levels`]: the endurance and heavy-load levels (V1).
//! - [`gear`]: the shoe and bag factor (V3, V4).
//! - [`ground`]: wet ground and sand (player-locomotion PL-V2).
//! - [`leg_injury`]: the walk injury variable (V6).
//! - [`base_speed`]: the base speed (V1, V5, V7, V8).
//! - [`variables`]: the walk, run, walk-injury and idle variables (V2, V12) and the [`Movement`] component.
//! - [`quirks`]: the kept oddities of the original, one switch each.

pub mod base_speed;
mod constants;
pub mod gear;
pub mod ground;
pub mod leg_injury;
pub mod levels;
pub mod quirks;
pub mod variables;

pub use base_speed::{BaseSpeedInputs, base_speed};
pub use gear::{GearFactors, gear_factors};
pub use ground::{GroundUnderfoot, ground_speed_penalty};
pub use leg_injury::walk_injury;
pub use levels::{endurance_level, heavy_load_level};
pub use quirks::MovementQuirks;
pub use variables::{Movement, SpeedInputs, SpeedVariables, speed_variables};
