//! The scene thread's questions as an app of its own, ticked once per request. The ladder of `serve` is the order of its stages: the
//! check of the held canvas, then drawing the part that changed again, then a larger canvas, then the canvas of the window itself; a
//! stage runs only when the ones before it did not answer.

pub mod conditions;
pub mod handoffs;
pub mod plugin;
pub mod resources;
pub mod stages;
pub mod systems;

#[cfg(test)]
mod fallback_tests;
