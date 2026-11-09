//! The 3D body of a character: the model as the renderer draws it, where it stands in the world picture, and the skin palette it is posed with.
//!
//! The stock draws a character as a skinned model through an orthographic camera that reproduces the tile projection (`spec/render/models-scene.md`
//! MS3 to MS7). Everything here is plain data in, plain data out; the GPU half lives in `pz-render-vanilla`.
//!
//! - [`body_model`]: the vertices, triangles and skin texture of the stock body, and the sex that picks them.
//! - [`load`]: reading the body from the install at run time.
//! - [`placement`]: the camera: the map from a point of the body to a pixel and a depth key of the world picture.
//! - [`palette`]: the skin palette a pose gives (the seam the animation plugin's pose comes through) and the bind pose.
//! - [`signature`]: a number that is equal for two bodies that are drawn the same.
//! - [`footprint`]: the invisible sprite that stands for the body in the picture's map, so a canvas knows when the body changed.

pub mod body_model;
pub mod footprint;
pub mod load;
pub mod palette;
pub mod placement;
pub mod pose;
pub mod signature;

pub use body_model::{BodyModel, BodySex, ModelVertex};
pub use footprint::{BodyFootprint, FootprintExtent, body_footprint, footprint_sprite};
pub use load::load_body_model;
pub use palette::{SkinPalette, bind_pose_palette, clip_start_palette, skin_palette_of_pose};
pub use placement::{BODY_UNIT_TILES, BodyPlacement, FRONT_OF_MESH, PixelsAndKey, RIGHT_OF_MESH};
pub use pose::BodyPose;
pub use pz_skeleton::Skeleton;
pub use signature::body_signature;
