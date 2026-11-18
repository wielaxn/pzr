//! The zombie as a target for the weapon work (queue task ZOMBIE-TESTBED, owner decision of 2026-11-17).
//!
//! A zombie placed here stands idle and inert (it sees and hears nothing), has a health, is dressed in an outfit on one of the four zombie skins
//! and plays the `zombie` animation set of the install: idle, and the stagger, the fall and the lying its fight state asks for. It is hit through
//! the zombies plugin's report queue with the numbers of `spec/sim/combat-hit.md`, and the rules of that spec decide its health, its push, its
//! stagger and its death. What this crate does not do is written in `docs/plans/agent-queue.md` under ZOMBIE-TESTBED and registered as
//! deviations (`D1500` and the rows after it).
//!
//! - [`logic`]: the skin rules ([`logic::skin`]) and the animation variables of a fight state ([`logic::animation_variables`]).
//! - [`ecs`]: [`ZombieTestbedPlugin`], the placement queue [`ZombiePlacements`] and the two systems.
//! - [`types`]: the [`PlacementRequest`].
//!
//! Entry points for the weapon work: place with [`ZombiePlacements::request`]; hit with `pz_zombies::FightReports::post_hit`; read
//! `pz_zombies::ZombieBody` (health, count, last hit), `pz_zombies::Fight` and `pz_zombies::FightEvents`.

pub mod ecs;
pub mod logic;
pub mod types;

pub use ecs::components::zombie_skin::ZombieSkin;
pub use ecs::plugin::ZombieTestbedPlugin;
pub use ecs::resources::zombie_placements::ZombiePlacements;
pub use ecs::systems::place_zombies::ZOMBIE_ANIMATION_KIND;
pub use types::debug_hit::DebugHit;
pub use types::placement_request::PlacementRequest;
