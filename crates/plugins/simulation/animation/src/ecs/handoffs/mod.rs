//! The values the animation systems hand to each other and to other plugins within one tick, one to a file. None survives the tick.

pub mod action_state_changes;
pub mod fired_events;
pub mod node_choices;
pub mod track_steps;

pub use action_state_changes::{ActionStateChange, ActionStateChanges};
pub use fired_events::FiredEvents;
pub use node_choices::{NodeChoice, NodeChoices};
pub use track_steps::{ActorTrackSteps, TrackSteps};
