//! Re-parenting of the people's bones (spec animation-clips AC20b): after the twist the thighs, clavicles and held items follow another bone
//! than the one the clips hang them on, so the legs keep the clip's pose while the spine turns.

mod reparent_pass;
mod reparented_bones;

pub use reparent_pass::reparent_bones;
pub use reparented_bones::{ReparentedBone, ReparentedBones};
