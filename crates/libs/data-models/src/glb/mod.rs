//! Reader for binary glTF files (`.glb`, spec models-formats MF6), through the `gltf` crate, mapped into plain types.

mod glb_file;
mod glb_mesh;
mod glb_skin;
mod reader;

pub use glb_file::GlbFile;
pub use glb_mesh::GlbMesh;
pub use glb_skin::GlbSkin;
pub use reader::read_glb;
