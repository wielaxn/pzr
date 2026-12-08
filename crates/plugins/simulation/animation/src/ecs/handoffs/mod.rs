//! The values the animation systems hand to each other and to other plugins within one tick, one to a file. None survives the tick.

pub mod action_state_changes;
pub mod attack_presses;
pub mod fired_events;
pub mod node_choices;
pub mod swing_moments;
pub mod track_steps;

pub use action_state_changes::{ActionStateChange, ActionStateChanges};
pub use attack_presses::{AcceptedPress, AttackPresses, PressedKey};
pub use fired_events::FiredEvents;
pub use node_choices::{NodeChoice, NodeChoices};
pub use swing_moments::SwingMoments;
pub use track_steps::{ActorTrackSteps, TrackSteps};
