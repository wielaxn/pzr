//! Assets: the install's image data, decoded when the renderer asks for it. So far texture packs (spec `spec/data/texture-packs.md`).
//!
//! - [`logic`]: the pack container with its pages and named sub-textures (C1 to C6), page images decoded to 8-bit straight-alpha RGBA
//!   with sub-textures cut out of them (D1 to D3), and the depth pictures of the tile sprites (`spec/render/draw-order.md` D1). Pure
//!   functions over bytes.
//! - [`ecs`]: [`AssetsPlugin`] and the [`TexturePacks`] resource it inserts.
//!
//! Nothing here uploads to a GPU; drawing (D4) belongs to the renderer.

pub mod ecs;
pub mod logic;

pub use ecs::plugin::AssetsPlugin;
pub use ecs::resources::texture_packs::{SubTextureRef, TexturePacks};
pub use logic::depth_map::{DEPTH_CELL_HEIGHT, DEPTH_CELL_WIDTH, DepthMap, decode_depth_map};
pub use logic::image::{ImageError, RgbaImage, decode_png, sub_texture_pixels};
pub use logic::texture_pack::{PackError, PackPage, SubTexture, read_texture_pack};
pub use logic::tile_packs::TILE_PACKS;
