//! The 3D body of a character: the model as the renderer draws it, where it stands in the world picture, and the skin palette it is posed with.
//!
//! The stock draws a character as a skinned model through an orthographic camera that reproduces the tile projection (`spec/render/models-scene.md`
//! MS3 to MS7). Everything here is plain data in, plain data out; the GPU half lives in `pz-render-vanilla`.
//!
//! - [`compose`]: the generated body texture: skin, dirt and blood, the cut by the visible parts, the garments without a mesh.
//! - [`body_model`]: the vertices, triangles and skin texture of the stock body, and the sex that picks them.
//! - [`load`]: reading the body from the install at run time.
//! - [`look`]: what the host says a character looks like: the body texture and the other meshes in drawing order.
//! - [`mesh_files`]: reading those meshes (garments, hair, beard) from the install.
//! - [`dressed_mesh`]: a mesh ready to draw with its tint and hue, and with the palette of its pose.
//! - [`placement`]: the camera: the map from a point of the body to a pixel and a depth key of the world picture.
//! - [`palette`]: the skin palette a pose gives (the seam the animation plugin's pose comes through) and the bind pose.
//! - [`shadow`]: the soft shadow on the ground under a character: the quad it covers and how dark it is.
//! - [`signature`]: a number that is equal for two bodies that are drawn the same.
//! - [`held_placement`]: where a held or attached item's model sits on its bone (the attachment points of the model scripts).
//! - [`footprint`]: the invisible sprite that stands for the body in the picture's map, so a canvas knows when the body changed.

pub mod body_model;
pub mod clip_sampler;
pub mod compose;
pub mod dressed_mesh;
pub mod footprint;
pub mod held_placement;
pub mod load;
pub mod look;
pub mod mesh_files;
pub mod palette;
pub mod placement;
pub mod pose;
pub mod preview_placement;
pub mod shadow;
pub mod signature;

pub use body_model::{BodyModel, BodySex, ModelVertex};
pub use clip_sampler::ClipSampler;
pub use dressed_mesh::{DressedMesh, NO_HUE, NO_TINT, PosedMesh};
pub use held_placement::{AttachmentPoint, held_matrix};
pub use footprint::{BodyFootprint, FootprintExtent, body_footprint, footprint_sprite};
pub use load::{load_body_model, load_body_skeleton};
pub use look::{CharacterLook, LookMesh, MeshCarrier, TextureCut};
pub use mesh_files::load_look_mesh;
pub use palette::{
	BindPose, SkinPalette, bind_pose_of, bind_pose_palette, clip_start_palette, clip_start_pose,
	model_space_of_pose, skin_palette_of_model_space, skin_palette_of_pose,
};
pub use placement::{BODY_UNIT_TILES, BodyPlacement, FRONT_OF_MESH, PixelsAndKey, RIGHT_OF_MESH};
pub use pose::BodyPose;
pub use pz_assets::RgbaImage;
pub use pz_skeleton::{BoneTransform, Mat4, Skeleton};
pub use shadow::{
	SHADOW_GONE_HEIGHT_LEVELS, SHADOW_MIN_EXTENT_TILES, SHADOW_PEAK_ALPHA, ShadowCorner, ShadowReach, reach_of_pose,
	shadow_corners, shadow_strength,
};
pub use signature::body_signature;
