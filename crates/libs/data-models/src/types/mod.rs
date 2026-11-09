//! The plain data the readers produce. One type per file. The clip types (`Clip`, `BoneTrack`, the keys) are the ones of `pz-skeleton`,
//! which the sampler reads, so a clip from any file format is the same type.

mod frame;
mod material;
mod matrix;
mod mesh;
mod skin;
mod skin_bone;
mod x_file;

pub use frame::Frame;
pub use material::Material;
pub use matrix::{IDENTITY_MATRIX, Matrix4};
pub use mesh::Mesh;
pub use skin::{LimitedInfluences, MAX_INFLUENCES_PER_VERTEX, Skin};
pub use skin_bone::SkinBone;
pub use x_file::XFile;
