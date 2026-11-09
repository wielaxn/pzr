//! Reader for FBX files (spec models-formats MF5), through the `ufbx` crate, mapped into plain types.

mod fbx_animation_stack;
mod fbx_file;
mod fbx_mesh;
mod fbx_node_counts;
mod reader;

pub use fbx_animation_stack::FbxAnimationStack;
pub use fbx_file::FbxFile;
pub use fbx_mesh::FbxMesh;
pub use fbx_node_counts::FbxNodeCounts;
pub use reader::read_fbx;
