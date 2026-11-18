//! Zombie behaviour: what a zombie is, what it notices and hears, whom it follows and how it walks a route.
//!
//! - [`logic`]: the pure rules: [`stats`](logic::stats) (speed kind, walking
//!   speed, sight and hearing), [`sound`](logic::sound), [`hearing`](logic::hearing) and [`reaction`](logic::reaction) (spec
//!   `sim/noise-hearing.md`), [`sight`](logic::sight) (spec `sim/client-rates.md` S1 to S8), and [`mind`](logic::mind),
//!   [`step`](logic::step) and [`route`](logic::route) (a zombie's goal and phase, one update of it, the route it walks; spec
//!   `sim/navigation.md` N16 to N22). The zombie is a `hecs` entity; its target is an `Entity`.
//! - [`ecs`]: [`ZombiesPlugin`], the noise queue and tunables as resources, the typed handoffs between
//!   the systems, and the systems of the Zombies stage (ecs.md 17.7).
//!
//! - The fight ([`ZombieFightPlugin`], [`logic::fight`]): what a zombie does once it reaches its target (lunge, attack, stagger back,
//!   knock-down, eat), its health and the hits that take it, the wounds its attacks make, and the thumps on doors and windows. It is a
//!   plugin of its own: an app without it has the zombies of the chase only. Every decision only the client that owns a zombie can make
//!   (an attack landing, a knock-down, a thump) comes in as a report in [`FightReports`].
//!
//! The population (how many zombies there are, where, and how they come and go with the loaded area) is in
//! [`logic::population`], run by the World-stage systems of the plugin when the app has a [`Population`] resource. An app that wants the zombies
//! of the population and none of their behaviour (the game session) adds [`PopulationPlugin`] instead of [`ZombiesPlugin`].

pub mod ecs;
pub mod headless;
pub mod logic;

pub use ecs::fight_plugin::ZombieFightPlugin;
pub use ecs::plugin::ZombiesPlugin;
pub use ecs::population_plugin::PopulationPlugin;
pub use ecs::resources::fight_reports::{
	Defense, FightEvent, FightEvents, FightReports, HitReport, LandingReport, ThumpReport,
};
pub use ecs::resources::noise_queue::NoiseQueue;
pub use ecs::resources::population::Population;
pub use logic::fight::attack_outcome::AttackOutcome;
pub use logic::fight::bite::{BiteVerdict, Side};
pub use logic::fight::slow::AttackSlow;
pub use logic::fight::state::{Downed, Fight, FightState, LastHit, ZombieBody};
pub use logic::fight::thump::ThumpTarget;
pub use logic::fight::tunables::FightTunables;
pub use logic::held_down::HeldDown;
pub use logic::inert::Inert;
pub use logic::no_attack::NoAttack;
pub use logic::mind::{Goal, Mind, Phase, ZombieState};
pub use logic::new_zombie::{ZombieBundle, new_zombie};
pub use logic::route::{
	CrossingKind, RouteDesk, RouteTicket, WalkedRoute, classify_crossing, piece_between,
};
pub use logic::sound::{Sound, SoundSource};
pub use logic::shoving::Shoving;
pub use logic::stats::{AcuityOption, SpeedKind, SpeedOption, ZombieLore, ZombieStats};
pub use logic::tunables::ZombieTunables;
pub use logic::wanderer::Wanderer;
pub use logic::{hearing, mind, reaction, route, sight, sound, stats, step, tunables};
pub use pz_actors::PlayerKind;
