//! The camera's resources, one per file: what it is told, what it keeps and what it publishes. The older module names `follow`, `frame`,
//! `options` and `surface` keep their paths below.

pub mod aim_input;
pub mod camera_frame;
pub mod camera_options;
pub mod camera_world;
pub mod followed_character;
pub mod interface_wheel;
pub mod pan_memory;
pub mod right_button_hold;
pub mod view_surface;

/// The followed character and the game around the camera.
pub mod follow {
	pub use super::camera_world::CameraWorld;
	pub use super::followed_character::FollowedCharacter;
	pub use crate::types::character_facts::CharacterFacts;
	pub use crate::types::vehicle_facts::VehicleFacts;
}

/// The frame state the camera publishes.
pub mod frame {
	pub use super::camera_frame::CameraFrame;
	pub use crate::types::camera_mode::CameraMode;
}

/// The camera's options.
pub mod options {
	pub use super::camera_options::CameraOptions;
}

/// The window size the camera's picture goes into.
pub mod surface {
	pub use super::view_surface::ViewSurface;
}
