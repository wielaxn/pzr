//! The scene file shared by the stock screenshot oracle and our offscreen render mode, and the shots it gives
//! (docs/dev/tool-formats.md, section 1.1).
//!
//! - [`SceneFile`] reads one scene file with the documented defaults.
//! - [`Shot`] is one output of a scene: the scene itself, or one of its phases.

mod climate;
mod error;
mod facing;
mod file;
mod objects;
mod shot;
mod support;

pub use climate::GlobalLightOverride;
pub use error::SceneError;
pub use facing::Facing;
pub use file::SceneFile;
pub use objects::{ExtraTile, Probe, SceneObject, SceneObjectKind, VisRequest};
pub use shot::{
	CharacterDrawing, DEBUG_NO_LIGHTING, DEBUG_VISION_POLYGON, PhaseInfo, PlayerMode, Shot,
	ShotSettings,
};
pub use support::unsupported_features;
