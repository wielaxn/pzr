//! Static map-object models drawn into a sprite: the mesh files of the install (`media/models_X`), the pose of their skeleton and a small
//! software drawing of one mesh with the orthographic camera that reproduces the tile projection (spec `spec/render/models-scene.md` MS3).
//!
//! Only what a map object with a skinned panel needs: no lights (the sprite is lit by its square like any other), no animation blending.

pub mod draw;
pub mod glb;
pub mod pose;

pub use draw::{Faces, ModelPicture, Placement, draw_model, draw_model_faces, draw_model_shaded, grey_of};
pub use glb::{Mesh, read_glb};
pub use pose::posed_positions;
