//! How much one update counts for: the mode a world runs in and the frame-time multiplier (spec `time/frame-time-multiplier.md`,
//! ledger time.rates.001).
//!
//! - [`logic`]: the pure rules, `mode.rs`, `multiplier.rs`.
//! - [`ecs`]: [`TimePlugin`], the [`UpdatePacing`] resource and the `time::pace_update` system of the Clock stage; the run loops of a program
//!   that ticks an app by itself ([`run_real_time`], [`run_ticks`]) and the signals that stop it ([`Signals`]).
//!
//! The scheduler's own `Time` resource (tick index, delta, game scale) lives in `pz-entities`; this plugin adds only what the scheduler's `Time`
//! had beyond it and the clock needs: the raw multiplier of each update.

pub mod ecs;
pub mod logic;

pub use ecs::plugin::TimePlugin;
pub use ecs::run_loop::{Driven, RealTime, run_real_time, run_ticks};
pub use ecs::shutdown::Signals;
pub use logic::mode::SimMode;
pub use logic::multiplier::{FrameTimeMultiplier, SmoothedUpdateRate, UpdatePacing};
