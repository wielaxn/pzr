//! The plain data of the player plugin that is not an ECS type, one to a file.

pub mod gait_toggles;
pub mod key_flow;
pub mod player_controls;
pub mod player_rules;
pub mod toggle_state;

pub use gait_toggles::GaitToggles;
pub use key_flow::KeyFlow;
pub use player_controls::PlayerControls;
pub use player_rules::PlayerRules;
pub use toggle_state::ToggleState;
