//! The whole simulation in one app, run again and again under every way the scheduler can run it.
//!
//! The harnesses prove the rules equal the oracle's; this crate proves the scheduler path: the plugins of the world, the climate, the
//! characters, the zombies with their population, the path finder, vision and audio on a real map, with scripted players, sounds and
//! edits, give one state hash whatever the executor, the thread count, the fusion of chains, the order of unordered systems or the
//! number of search workers (ecs.md section 40).

pub mod census;
pub mod fight_scene;
pub mod run;
pub mod scene;
pub mod script;
pub mod state_hash;
pub mod variation;
