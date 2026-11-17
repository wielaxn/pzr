//! The plain data of the player plugin that is not an ECS type, one to a file.

pub mod fall;
pub mod fall_severity;
pub mod gait_toggles;
pub mod held_keys;
pub mod interact_result;
pub mod interact_side;
pub mod interact_timer;
pub mod key_flow;
pub mod landing;
pub mod player_controls;
pub mod player_rules;
pub mod toggle_state;
pub mod vault_outcome;
pub mod vault_travel;
pub mod window_slide;

pub use fall::Fall;
pub use fall_severity::FallSeverity;
pub use gait_toggles::GaitToggles;
pub use held_keys::HeldKeys;
pub use interact_result::{Found, InteractResult, WindowContext};
pub use interact_side::{Facing8, SidesToTry, sides_to_try};
pub use interact_timer::{HOLD_SECONDS, Held, InteractTimer};
pub use key_flow::KeyFlow;
pub use landing::{Landing, LandingClass};
pub use player_controls::PlayerControls;
pub use player_rules::PlayerRules;
pub use toggle_state::ToggleState;
pub use vault_outcome::VaultOutcome;
pub use vault_travel::VaultTravel;
pub use window_slide::WindowSlide;
