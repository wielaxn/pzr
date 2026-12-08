//! The generated texture of a character: the skin with its dirt and blood, cut by the masks of the visible parts, with the garments that have
//! no mesh drawn over it. Pure functions over decoded pictures. spec: render.models.materials.001 MM5 to MM9, MM12.
//!
//! - [`blood_parts`]: the 18 blood body parts and their picture names (MM6).
//! - [`install_files`]: finding an install file by a name in any letter case.
//! - [`overlay_arithmetic`]: the arithmetic of one dirt or blood layer (MM9), the numbers of the install's mask shaders.
//! - [`hue_shift`]: the hue rotation of a garment (MM12).
//! - [`picture_ops`]: the per-pixel steps the composer is made of: cut by a mask, tint, hue, draw one picture over another.
//! - [`mask_pictures`]: reading the part masks, the blood masks and the overlays from the install.
//! - [`body_texture`]: the whole body texture (MM7, MM8b).
//! - [`texture_cut`]: the cut of a mesh's own texture by the mask pictures of the parts no outer garment covers (CL3).

pub mod blood_parts;
pub mod body_texture;
pub mod hue_shift;
pub mod install_files;
pub mod mask_pictures;
pub mod overlay_arithmetic;
pub mod picture_ops;
pub mod texture_cut;

pub use blood_parts::BloodBodyPart;
pub use body_texture::{BloodAmount, BodyTextureInputs, GarmentLayer, compose_body_texture};
pub use mask_pictures::{ComposerPictures, DEFAULT_MASKS_FOLDER, PartMasks, load_composer_pictures};
pub use texture_cut::cut_texture;
