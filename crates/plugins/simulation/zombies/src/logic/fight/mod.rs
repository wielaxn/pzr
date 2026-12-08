//! The pure rules of the fight that follows a chase: the cycle of states after a zombie reaches its target (lunge, attack, stagger back,
//! knock-down, eat), the zombie's health, what a thump does to a door or a window, and the streams the fight draws from.
//!
//! What the server can say, and what only the client that owns the zombie can (spec `sim/zombie-behaviour.md`, "Behaviour"): the numbers
//! here are the spec's durations, speeds and damages. When an attack lands, on which part, and whether a hit knocks a zombie down are
//! the client's decisions and arrive as reports (`FightReports` in the ecs side of this plugin); the rules apply them. The bite of a zombie's own attack
//! is judged here too ([`bite`]): it lands a measured time after the attack starts, if the target is still there, in the open and not shoving it away.

pub mod attack_outcome;
pub mod bite;
pub mod body;
pub mod crowd_census;
pub mod cycle;
pub mod motion;
pub mod shove_slide;
pub mod slow;
pub mod state;
pub mod state_name;
pub mod streams;
pub mod thump;
pub mod tunables;
