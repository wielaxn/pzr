//! The plain data types of the animation plugin, one to a file.

mod action_machine_state;
mod animation_event;
mod found_entry;
mod layer;
mod live_node;
mod live_track;
mod pose_finish;
mod tie_rule;
mod track_step;
mod transition_track;
mod variable_value;

pub use action_machine_state::{ActionMachineState, HISTORY_DEPTH};
pub use animation_event::AnimationEvent;
pub use found_entry::FoundEntry;
pub use layer::Layer;
pub use live_node::LiveNode;
pub use live_track::LiveTrack;
pub use pose_finish::PoseFinish;
pub use tie_rule::TieRule;
pub use track_step::TrackStep;
pub use transition_track::TransitionTrack;
pub use variable_value::{VariableValue, parse_number};
