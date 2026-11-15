//! Floor items: the things lying on the squares (dropped, filled in, placed on a table), drawn as pictures of their models (spec
//! `spec/render/items-on-surfaces.md`).
//!
//! - [`FloorItem`]: one item with its square, its place inside it, its height and its turn.
//! - [`ItemLooks`]: which model (or icon) each item type shows, read from the item and model scripts.
//! - [`ItemModels`]: the mesh and texture of a model, read from the install once.
//! - [`item_picture`]: the picture of one item at its place, made like the sprites of the world (a picture in its square's frame).
//! - [`sprite_name`]: the name under which the picture joins the square's sprites.

mod floor_item;
mod item_look;
mod item_looks;
mod item_models;
mod item_picture;
mod item_pictures;
mod scene_items;
mod sprite_name;

pub use floor_item::FloorItem;
pub use item_look::{ItemLook, WorldAttachment};
pub use item_looks::ItemLooks;
pub use item_models::{ItemModel, ItemModels, ModelLight, Orientation};
pub use item_picture::item_picture;
pub use item_pictures::draw_item_pictures;
pub use scene_items::scene_items;
pub use sprite_name::{FLOOR_ITEM_PREFIX, floor_item_from_name, floor_item_name};
