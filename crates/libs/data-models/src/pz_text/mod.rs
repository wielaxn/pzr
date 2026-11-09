//! Reader for the game's own text model format, `media/models/*.txt` (spec models-formats MF7): 45 static vehicle meshes and wheels
//! and one skinned mesh.

mod lines;
mod reader;
mod text_animation;
mod text_bone;
mod text_model;
mod vertex_element;

pub use reader::read_text_model;
pub use text_animation::{TextAnimation, TextAnimationFrame};
pub use text_bone::TextBone;
pub use text_model::TextModel;
pub use vertex_element::VertexElement;
