//! What a character is drawn with: the list of meshes of its body, clothes, hair and beard, in drawing order, and the texture layers that
//! the clothes without a mesh put on the body. Pure functions over the worn items and the appearance files. spec: render.models.assembly.001
//! MA1 to MA9, render.models.materials.001 MM1, MM11.
//!
//! - [`mesh_spec`]: the description of one mesh and of one texture layer.
//! - [`layer_coverage`]: how the picture of a garment, a mesh's texture or a texture layer, is cut by the garments worn outside it (CL2 to CL4, CL6).
//! - [`item_visibility`]: which worn items another item's location hides and which use their alternate model (MA3, the Lua-built matrix).
//! - [`clothing_mesh`]: the mesh or texture layer of one worn item (MA4).
//! - [`head_meshes`]: hair and beard (MA7).
//! - [`held_meshes`]: the meshes of what the hands hold (HI8 to HI10).
//! - [`body_mask`]: which parts of the body the worn clothes leave visible (MM5).
//! - [`skin`]: the body mesh and the skin texture file of a person (MA1, MM1).
//! - [`assemble`]: the whole list in drawing order (MA8).

pub mod assemble;
pub mod body_mask;
pub mod clothing_mesh;
pub mod head_meshes;
pub mod held_meshes;
pub mod item_visibility;
pub mod layer_coverage;
pub mod mesh_spec;
pub mod skin;

pub use assemble::{AssemblyInputs, CharacterAssembly, HairLook, assemble_character};
pub use body_mask::{BodyPart, BodyPartMask};
pub use held_meshes::{AttachmentValues, HeldCarrier, HeldMesh, attached_meshes, held_meshes};
pub use layer_coverage::{LayerCoverage, coverage_of, parts_left_by, skin_masks_folder};
pub use mesh_spec::{Attachment, MeshRole, MeshSpec, TextureLayer};
pub use skin::{BodyMesh, skin_texture_name};
