//! Foundations shared by every crate: typed ids, simulation ticks and in-game time, the world's random number
//! generator, and the crate error type.
//!
//! Nothing here knows about game domains. Domain crates build on these types:
//!
//! - [`ids`]: typed ids. [`Id`] is a number tagged with the kind of thing it names; [`IdSequence`] hands
//!   them out.
//! - [`time`]: [`Tick`] is the fixed simulation step and [`TickRate`] says how many run per second (it belongs to a world: [`SERVER_TICK_RATE`], [`CLIENT_TICK_RATE`]); [`GameTime`] is the in-game clock.
//! - [`rng`]: [`WorldRng`] is the seedable generator all simulation randomness comes from, with per-worker
//!   streams.
//! - [`error`]: the crate error type, [`CoreError`].

pub mod error;
pub mod ids;
pub mod rng;
pub mod time;

pub use error::CoreError;
pub use ids::{Id, IdSequence};
pub use rng::WorldRng;
pub use time::{
	CLIENT_TICK_RATE, DEFAULT_GAME_SECONDS_PER_WALL_SECOND, GameTime, SERVER_TICK_RATE, Tick,
	TickRate,
};
