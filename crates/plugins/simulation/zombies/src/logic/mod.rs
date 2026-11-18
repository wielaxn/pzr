//! The pure rules of zombie behaviour: no entities, no resources, no scheduler. The rules of `pz-zombies` with
//! the module paths edited and the entity handle replaced by `hecs::Entity`.

pub mod answers;
pub mod crossing;
pub mod fight;
pub mod follow;
pub mod hearing;
pub mod held_down;
pub mod inert;
pub mod mind;
pub mod new_zombie;
pub mod no_attack;
pub mod perceive;
pub mod plan;
pub mod population;
pub mod reaction;
pub mod route;
pub mod shoving;
pub mod sight;
pub mod sound;
pub mod stats;
pub mod step;
pub mod target;
pub mod tunables;
pub mod wander;
pub mod wanderer;
