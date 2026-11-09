//! Readers for the model and animation files of the install (spec `render/models-formats.md`, `render/animation-clips.md`).
//!
//! - [`x_text`]: DirectX text files, the format of the 1,781 model files of `media/models_X` and the 2,232 clip files of `media/anims_X`.
//! - [`pz_text`]: the game's own text model format of `media/models` (vehicles).
//!
//! The readers are pure: they take bytes and return plain data ([`types`]). Finding and reading the files is the caller's work.

mod decimal;
mod error;
pub mod fbx;
pub mod glb;
pub mod install;
pub mod pz_text;
pub mod types;
pub mod x_text;

pub use error::ModelError;
pub use pz_skeleton::{BoneTrack, Clip, ClipLibrary, RotationKey, VectorKey};
pub use types::*;
