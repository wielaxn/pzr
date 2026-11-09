//! The placeholder character: a plain upright capsule with a facing mark, standing at the played character's feet.
//!
//! It stands in for the real 3D character until the model, animation and shadow tasks land (`docs/plans/agent-queue.md`, tasks M1 to
//! M14). It is drawn as one sprite of the world picture: a picture made here, ordered by the depth rule of the stock body
//! (`spec/render/models-scene.md` MS6, MS7), so the walls, fences and trees of the world cover it where they are nearer. Nothing here
//! reads the world; every function is plain data in, plain data out.
//!
//! - [`shape`]: the size of the body in pixels and the capsule's outline.
//! - [`mark`]: where the facing mark sits on the body for each of the eight directions.
//! - [`picture`]: the colour and depth pictures of the capsule, one per direction.
//! - [`depth`]: the tile and depth shift that put the picture where the stock body lies against the tiles.
//! - [`sprite`]: the placed sprite of a character at a place.

pub mod depth;
pub mod mark;
pub mod picture;
pub mod shape;
pub mod sprite;

pub use picture::{PlaceholderPictures, picture_name};
pub use sprite::placeholder_sprite;
