//! Zombie behaviour: what a zombie is, what it notices and hears, whom it follows and how it walks a route.
//!
//! Built so far (the first behaviour, no combat; the population is in [`population`]):
//!
//! - [`stats`]: a zombie's speed kind, walking speed, sight and hearing statistics and strength, drawn from the `ZombieLore` options.
//! - [`sound`] and [`hearing`]: a sound, its worth to a zombie and who responds (spec `sim/noise-hearing.md`); [`reaction`]: the timing
//!   of the response.
//! - [`sight`]: the cone and the distance law of a zombie noticing a player (spec `sim/client-rates.md` S1 to S8), over `pz-vision`'s
//!   line of sight.
//! - [`mind`], [`step`] and [`route`]: a zombie's goal and phase, one update of it, and the route it walks with the things on it to
//!   cross (spec `sim/navigation.md` N16 to N22).
//! - [`ZombieSystem`]: the Zombies phase's work over all zombies.
//! - [`population`]: how many zombies there are, where they stand, how they come and go with the loaded area (spec `sim/zombie-population.md`).
//!
//! The design is in `docs/design/zombies.md`. The simulation (`pz-sim`) owns the path finder and the sound queue and gives them to the
//! system through [`RouteDesk`] and [`ZombieTick`]; this crate depends on neither it nor the path service.

mod crossing;
pub mod hearing;
pub mod mind;
pub mod population;
pub mod reaction;
pub mod route;
pub mod sight;
pub mod sound;
pub mod stats;
pub mod step;
mod system;
pub mod tunables;

pub use mind::{Goal, Mind, Phase, ZombieState};
pub use route::{
	CrossingKind, RouteDesk, RouteTicket, WalkedRoute, classify_crossing, piece_between,
};
pub use sound::{Sound, SoundSource};
pub use stats::{AcuityOption, SpeedKind, SpeedOption, ZombieLore, ZombieStats};
pub use system::{ZombieBundle, ZombieSystem, ZombieTick};
pub use tunables::ZombieTunables;
