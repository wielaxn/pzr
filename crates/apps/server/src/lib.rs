//! The dedicated server: a wrapper that picks the plugins of one app and runs its fixed tick.
//!
//! - [`args`]: the command line, turned into plain options; [`holder`]: the commands and options of ours behind the word `pzr` (`clap`).
//! - [`sandbox_lookup`]: the sandbox variables as the numbers the population and the clock read.
//! - [`simulation`]: which plugins the app has and in what order. The client's in-process server uses the same function, so single-player
//!   and the dedicated server cannot drift apart.
//! - [`serve`]: the wiring of a run: the net socket, the Lua host, the loop of `pz-time` with a few hooks, the report.
//!
//! The rules are the plugins': the loops and signals are `pz-time`'s, the settings are `pz-settings`', the saves are `pz-persistence`'s, the
//! event log and report files are `pz-net`'s, the Lua host is `pz-lua-api`'s, the population is `pz-zombies`'.

pub mod args;
pub mod holder;
pub mod sandbox_lookup;
pub mod serve;
pub mod simulation;
