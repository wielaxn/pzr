//! Foundations shared by every crate: typed ids, simulation ticks and in-game time, the world's random number
//! generator, and the crate error type.
//!
//! Nothing here knows about game domains. Domain crates build on these types:
//!
//! - [`ids`]: typed ids. [`Id`] is a number tagged with the kind of thing it names; [`IdSequence`] hands
//!   them out.
//! - [`time`]: [`Tick`] is the fixed simulation step and [`TickRate`] says how many run per second (it belongs to a world: [`SERVER_TICK_RATE`], [`CLIENT_TICK_RATE`]); [`GameTime`] is the in-game clock.
//! - [`calendar`]: [`CalendarDate`], the month lengths and leap years, the calendar object's fields and what the start options (`StartYear`, `StartTime`, `DayLength`) mean.
//! - [`player`]: [`LocalPlayerId`], the index every per-player value (vision, cut-away flags) is keyed by.
//! - [`rng`]: [`WorldRng`] is the seedable generator all simulation randomness comes from, with per-worker
//!   streams.
//! - [`error`]: the crate error type, [`CoreError`].
//! - [`hash`]: [`sha256_hex`](hash::sha256_hex), the one SHA-256 helper.
//! - [`local_config`]: [`repo_root`](local_config::repo_root) and [`oracle_install`](local_config::oracle_install), the repository root and the install named in `.local/config.toml`.
//! - [`seed`]: [`WorldSeed`], the text a world is made from and the number derived from it, and [`text_hash`](seed::text_hash).

pub mod calendar;
pub mod error;
pub mod hash;
pub mod ids;
pub mod local_config;
pub mod player;
pub mod rng;
pub mod seed;
pub mod time;

pub use calendar::{CalendarDate, CalendarFields};
pub use error::CoreError;
pub use ids::{Id, IdSequence};
pub use player::{LocalPlayerId, MAX_LOCAL_PLAYERS};
pub use rng::WorldRng;
pub use seed::WorldSeed;
pub use time::{
	CLIENT_TICK_RATE, DEFAULT_GAME_SECONDS_PER_WALL_SECOND, GameTime, SERVER_TICK_RATE, Tick,
	TickRate,
};
